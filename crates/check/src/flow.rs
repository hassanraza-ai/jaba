use jaba_ir::*;
use jaba_source::{Res, err};
use std::collections::{HashMap, HashSet};
// For each transfer, follow all reachable successors until the binding
// is overwritten or dropped. A read on any such path is invalid.
pub fn moves(b: &Body, types: &[Ty]) -> Res<()> {
    use Inst::*;
    let labels: HashMap<_, _> = b
        .code
        .iter()
        .enumerate()
        .filter_map(|(i, (_, x))| {
            if let Label(l) = x {
                Some((*l, i))
            } else {
                None
            }
        })
        .collect();
    for (i, (p, inst)) in b.code.iter().enumerate() {
        let Set(_, Op::Read(a, true)) = inst else {
            continue;
        };
        if types[*a] & OWNED == Ty::EMPTY {
            continue;
        }
        let mut seen = HashSet::new();
        let mut work = vec![i + 1];
        while let Some(pc) = work.pop() {
            if !seen.insert(pc) {
                continue;
            }
            let Some((at, op)) = b.code.get(pc) else {
                continue;
            };
            match op {
                Loan { root: r, .. } | Set(_, Op::Read(r, _)) if r == a => {
                    return Err(err(*at, 3001, "دا قيمت مخکې انتقال شوے دے")
                        .related(*p)
                        .hint("نوے مالک وکاروه"));
                }
                Set(r, _) | Drop(r) if r == a => continue,
                Return(_) | Trap => continue,
                Jump(l) => {
                    work.push(labels[l]);
                    continue;
                }
                False(_, l) | Supplied(_, l) => work.push(labels[l]),
                _ => {}
            }
            work.push(pc + 1)
        }
    }
    Ok(())
}

pub(super) fn unhandled(w: &super::World<'_>, id: Id, p: usize) -> jaba_source::Error {
    let ty = w.types.domain[id];
    let arms = if w
        .registry
        .outcome(ty)
        .is_some_and(|(_, reason)| reason.is_some())
    {
        "کامياب او غلطي"
    } else {
        "شته او نشته"
    };
    err(p, 2034, format!("«{}» بې ځوابه پاتې دے", w.types.show(ty)))
        .hint(format!("په «وګوره» کښې {arms} وليکه يا قيمت واپس ورکړه"))
}

/// A new outcome in a local slot must reach a read on every path before
/// replacement, scope exit or return. Discarded expression statements are
/// checked independently after type inference, including direct calls.
pub(super) fn outcomes(b: &Body, w: &super::World<'_>) -> Res<()> {
    use Inst::*;
    let needs =
        |id: &Id| w.bindings.contains(id) && w.registry.outcome(w.types.domain[*id]).is_some();
    let mut starts = vec![];
    let mut labels = HashMap::new();
    for (i, (_, op)) in b.code.iter().enumerate() {
        match op {
            Set(r, _) if needs(r) => starts.push((i + 1, *r)),
            Label(n) => {
                labels.insert(*n, i);
            }
            _ => {}
        }
    }
    for (i, r) in b.params.iter().enumerate() {
        if needs(r) {
            let begin = b
                .code
                .iter()
                .find_map(|(_, s)| match s {
                    Supplied(k, l) if *k == i => Some(labels[l] + 1),
                    _ => None,
                })
                .unwrap_or(0);
            starts.push((begin, *r));
        }
    }
    for (start, id) in starts {
        let mut seen = HashSet::new();
        let mut todo = vec![start];
        while let Some(pc) = todo.pop() {
            if !seen.insert(pc) {
                continue;
            }
            let Some((p, op)) = b.code.get(pc) else {
                return Err(unhandled(w, id, w.types.at[id]));
            };
            let missed = || {
                let e = unhandled(w, id, w.types.at[id]);
                if *p == 0 || *p == e.p {
                    e
                } else {
                    e.related(*p)
                }
            };
            match op {
                Set(_, Op::Read(r, _)) if *r == id => continue,
                Set(r, _) | Drop(r) if *r == id => return Err(missed()),
                Label(l) if w.pattern_failures.get(&id) == Some(l) => continue,
                Trap => continue,
                Return(_) => return Err(missed()),
                Jump(l) => {
                    todo.push(labels[l]);
                    continue;
                }
                False(_, l) | Supplied(_, l) => todo.push(labels[l]),
                _ => {}
            }
            todo.push(pc + 1);
        }
    }
    Ok(())
}

/// Visit both clean and invalidated paths. An intervening conflict matters
/// only when a later use of this reference is reachable before scope exit.
/// A new loop iteration may create a fresh loan at the same instruction.
pub(super) fn loans(b: &Body, types: &[Ty]) -> Res<()> {
    use Inst::*;
    let labels: HashMap<_, _> = b
        .code
        .iter()
        .enumerate()
        .filter_map(|(pc, (_, op))| {
            if let Label(l) = op {
                Some((*l, pc))
            } else {
                None
            }
        })
        .collect();
    for (i, (origin, op)) in b.code.iter().enumerate() {
        let Loan {
            root,
            alias,
            exclusive,
        } = op
        else {
            continue;
        };
        let mut seen = HashSet::new();
        let mut todo = vec![(i + 1, None)];
        while let Some((pc, mut conflict)) = todo.pop() {
            if !seen.insert((pc, conflict.is_some())) {
                continue;
            }
            let Some((pos, inst)) = b.code.get(pc) else {
                continue;
            };
            if matches!(inst,Through(a) if a==alias) {
                if let Some(at) = conflict {
                    return Err(err(at, 3006, "حواله لا استعمالېږي")
                        .related(*origin)
                        .later_use(*pos)
                        .hint("اول د حوالې کار ختم کړه، بيا مالک بدل کړه"));
                }
            }
            let own = pc > 0 && matches!(b.code[pc-1].1,Through(a) if a==*alias);
            match inst {
                Loan { alias: a, .. } | Drop(a) if a == alias => continue,
                Set(r, _) | Drop(r) if !own && r == root => {
                    conflict.get_or_insert(*pos);
                }
                Set(_, Op::Read(r, take))
                    if !own
                        && r == root
                        && (*exclusive || *take && types[*r] & OWNED != Ty::EMPTY) =>
                {
                    conflict.get_or_insert(*pos);
                }
                Loan {
                    root: r,
                    exclusive: other,
                    ..
                } if r == root && (*other || *exclusive) => {
                    conflict.get_or_insert(*pos);
                }
                Return(_) | Trap => continue,
                Jump(l) => {
                    todo.push((labels[l], conflict));
                    continue;
                }
                False(_, l) | Supplied(_, l) => todo.push((labels[l], conflict)),
                _ => {}
            }
            todo.push((pc + 1, conflict));
        }
    }
    Ok(())
}
