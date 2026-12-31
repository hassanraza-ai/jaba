//! Elide a temporary retain only for an adjacent, single, read-only consumer.
//! Never forward through a label, a mutable operation or a debugger probe.
use super::*;

fn operands(op: &Op, mut visit: impl FnMut(Id)) {
    match op {
        Op::Literal(_) => {}
        Op::Read(a, _) | Op::Unary(_, a) => visit(*a),
        Op::Binary(_, a, b) | Op::Index(a, b) => {
            visit(*a);
            visit(*b);
        }
        Op::Array(xs)
        | Op::Format(xs)
        | Op::Record(_, xs)
        | Op::Builtin(_, xs)
        | Op::Foreign(_, xs) => xs.iter().copied().for_each(visit),
        Op::Call(_, xs) | Op::Spawn(_, xs) => xs.iter().flatten().copied().for_each(visit),
        Op::Apply(_, xs, env) => {
            xs.iter().copied().for_each(&mut visit);
            if let Some((id, _)) = env {
                visit(*id);
            }
        }
    }
}

pub(super) fn forward(body: &Body, types: &[Ty]) -> HashMap<usize, (Id, Id)> {
    // Exactly one definition and one use, including all edges and unreachable
    // blocks. A drop is safe on an empty slot and never observes its value.
    let mut refs = HashMap::<Id, usize>::new();
    let mut mark = |id| *refs.entry(id).or_default() += 1;
    for &id in &body.params {
        mark(id);
    }
    for &(id, _) in &body.locals {
        mark(id);
    }
    for (_, inst) in &body.code {
        match inst {
            Set(id, op) => {
                mark(*id);
                operands(op, &mut mark);
            }
            False(id, _) | Return(id) | Through(id) => mark(*id),
            Loan { root, alias, .. } => {
                mark(*root);
                mark(*alias);
            }
            Label(_) | Jump(_) | Supplied(..) | Drop(_) | Trap => {}
        }
    }
    let mut uses = HashMap::new();
    for (pc, pair) in body.code.windows(2).enumerate() {
        let (Set(tmp, Op::Read(src, false)), Set(_, consumer)) = (&pair[0].1, &pair[1].1) else {
            continue;
        };
        if refs[tmp] != 2
            || tmp == src
            || types[*src] & (TEXT | ARRAY | DICT | NOMINAL) == Ty::EMPTY
        {
            continue;
        }
        if matches!(
            consumer,
            Op::Index(..)
                | Op::Binary(..)
                | Op::Format(_)
                | Op::Call(..)
                | Op::Builtin(
                    "len" | "index" | "field" | "tag" | "print" | "duplicate" | "sum" | "count",
                    _
                )
        ) {
            operands(consumer, |id| {
                if id == *tmp {
                    uses.insert(pc + 1, (*tmp, *src));
                }
            });
        }
    }
    uses
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_immediate_read_may_use_the_original_handle() {
        let mut b = Body {
            code: vec![
                (0, Set(1, Op::Read(0, false))),
                (1, Set(2, Op::Builtin("len", vec![1]))),
                (1, Drop(1)),
            ],
            ..Body::default()
        };
        let map = |b: &Body| forward(b, &[TEXT, TEXT, INT]);
        assert_eq!(map(&b).get(&1), Some(&(1, 0)));
        b.code.push((2, Return(1)));
        assert!(map(&b).is_empty());
        b.code.pop();
        b.code.insert(1, (1, Label(5)));
        assert!(map(&b).is_empty());
        b.code.remove(1);
        b.locals.push((1, "name".into()));
        assert!(map(&b).is_empty());
        b.locals.clear();
        b.code[1].1 = Set(2, Op::Builtin("append", vec![1, 0]));
        assert!(map(&b).is_empty());
    }
}
