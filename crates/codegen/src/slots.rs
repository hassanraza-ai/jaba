//! Specialize scalar storage and elide copies for adjacent read-only consumers.
//! Never forward through a label, a mutable operation or a debugger probe.
use super::*;

/// The append result must move straight back to its root. A loan marker,
/// label, other use or copied result keeps the two-handle implementation.
pub(super) fn append_move(b: &Body, pc: usize, types: &[Ty]) -> Option<(Id, Id)> {
    let Set(tmp, Op::Builtin("append", args)) = &b.code[pc].1 else {
        return None;
    };
    let &[root, item] = args.as_slice() else {
        return None;
    };
    let (_, Set(dst, Op::Read(src, true))) = b.code.get(pc + 1)? else {
        return None;
    };
    (*dst == root
        && src == tmp
        && root != *tmp
        && item != root
        && item != *tmp
        && types[root] == types[*tmp]
        && types[root] & ARRAY != Ty::EMPTY)
        .then_some((root, item))
}

/// Only these exact types can bypass retain and release. Every such slot
/// starts empty and accepts only validated, non-owning values on live paths.
pub(super) fn scalar_tag(ty: Ty) -> Option<u8> {
    match ty {
        INT => Some(1),
        BOOL => Some(2),
        CHAR => Some(3),
        DECIMAL => Some(8),
        _ => None,
    }
}

/// Preserve checked arithmetic and its fault values. Keep decimal scaling
/// and equality on other types on their original runtime paths.
pub(super) fn scalar_op(x: &Op, types: &[Ty], r: &impl Fn(Id) -> String) -> Option<String> {
    match *x {
        // Checked producers write tag and payload separately. Reuse the
        // verified tag so a read only needs the payload, avoiding a wider
        // load immediately after those two stores in tight native loops.
        Op::Read(src, _) => Some(format!("(V){{{},{}.n}}", scalar_tag(types[src])?, r(src))),
        Op::Unary("-", a) if types[a] == INT => Some(format!("calc('-',0,{}.n)", r(a))),
        Op::Binary(op, a, b) if types[a] == INT && types[b] == INT => {
            let (a, b) = (r(a), r(b));
            match op {
                "==" | "!=" => Some(format!("BOOL({a}.n{op}{b}.n)")),
                "+" | "-" | "*" | "/" | "%" | "**" => {
                    let op = if op == "**" { "^" } else { op };
                    Some(format!("calc('{op}',{a}.n,{b}.n)"))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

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
                    "len"
                        | "index"
                        | "field"
                        | "tag"
                        | "print"
                        | "duplicate"
                        | "sum"
                        | "count"
                        | "parse_int"
                        | "lines"
                        | "trim"
                        | "split",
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
    fn append_requires_an_immediate_move_to_the_same_distinct_owner() {
        let mut b = Body {
            code: vec![
                (0, Set(2, Op::Builtin("append", vec![0, 1]))),
                (0, Set(0, Op::Read(2, true))),
            ],
            ..Body::default()
        };
        let types = [INT.array(), INT, INT.array(), INT.array()];
        assert_eq!(append_move(&b, 0, &types), Some((0, 1)));
        for next in [
            Set(0, Op::Read(2, false)),
            Set(3, Op::Read(2, true)),
            Set(0, Op::Read(3, true)),
            Through(0),
            Label(1),
            Drop(0),
        ] {
            b.code[1].1 = next;
            assert_eq!(append_move(&b, 0, &types), None);
        }
        b.code[1].1 = Set(0, Op::Read(2, true));
        for args in [vec![0, 0], vec![0, 2], vec![0], vec![3, 1]] {
            b.code[0].1 = Set(2, Op::Builtin("append", args));
            assert_eq!(append_move(&b, 0, &types), None);
        }
    }

    #[test]
    fn only_plain_values_use_scalar_slots() {
        assert_eq!(
            [INT, BOOL, CHAR, DECIMAL].map(scalar_tag),
            [Some(1), Some(2), Some(3), Some(8)]
        );
        for ty in [
            TEXT,
            INT.array(),
            NOMINAL,
            DICT,
            TASK,
            LOCK,
            GUARD,
            CHANNEL,
            UNIT,
            NUMBER,
        ] {
            assert_eq!(scalar_tag(ty), None);
        }
        let r = |i| format!("r[{i}]");
        for op in ["+", "==", "**"] {
            assert!(scalar_op(&Op::Binary(op, 0, 1), &[DECIMAL, DECIMAL], &r).is_none());
        }
    }

    #[test]
    fn scalar_frame_preserves_snapshots_and_debug_layout() {
        // Snapshot is the one operation allowed to inspect a dropped value.
        let program = Program {
            entry: Some(0),
            exports: vec![],
            types: vec![INT, TEXT, INT, UNIT],
            bodies: vec![Body {
                regs: vec![0, 1, 2, 3],
                locals: vec![(0, "n".into())],
                statements: vec![(0, 0)],
                code: vec![
                    (0, Set(0, Op::Literal(Lit::Int(7)))),
                    (0, Set(1, Op::Literal(Lit::Text("file".into())))),
                    (0, Set(2, Op::Read(0, false))),
                    (0, Drop(2)),
                    (0, Set(3, Op::Builtin("snapshot", vec![1, 2]))),
                    (0, Return(3)),
                ],
                ..Body::default()
            }],
        };
        let files = &[(0, "test", "")];
        let debug = translation_unit(&program, files, true).unwrap();
        assert!(debug.contains("replace(&r[2],slot_copy(r[0]))"));
        assert!(debug.contains("jb_debug(file0,1,r,vars+1,1,depth)"));
        assert!(debug.contains("cleanup: for(size_t i=4;"));
        let normal = translation_unit(&program, files, false).unwrap();
        if std::env::var_os("JABA_NO_SLOT_OPT").is_none() {
            assert!(normal.contains("r[3]=(V){1,r[2].n};\nr[3]=ZERO;"));
            assert!(normal.contains("jb_snapshot(r[0],r[3])"));
            assert!(normal.contains("cleanup: for(size_t i=2;"));
        } else {
            assert!(normal.contains("replace(&r[2],slot_copy(r[0]))"));
        }
    }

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
