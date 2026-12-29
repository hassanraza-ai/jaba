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
        if types[*a] & OWNED == 0 {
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
                Set(_, Op::Read(r, _)) if r == a => {
                    return Err(err(*at, 3001, "دا قيمت مخکې انتقال شوے دے")
                        .related(*p)
                        .hint("نوے مالک وکاروه"));
                }
                Set(r, _) | Drop(r) if r == a => continue,
                Return(_) => continue,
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
