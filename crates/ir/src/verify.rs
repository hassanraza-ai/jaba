//! Validate register ownership and definite initialization independently of
//! the source checker. Hold bitsets only at branch targets, never per instruction.
use super::*;
use std::collections::{BTreeSet, HashMap};

pub(super) struct Frame {
    pub labels: HashMap<usize, usize>,
    optional: HashSet<usize>,
    aliases: HashSet<Id>,
    result: Option<Ty>,
}

impl Frame {
    pub fn new(b: &Body, types: &[Ty]) -> Res<Self> {
        use Inst::*;
        let mut labels = HashMap::new();
        let mut optional = HashSet::new();
        let mut aliases = HashSet::new();
        let mut result = None;
        let invalid = |p| err(p, 9003, "ناسم منځنی کوډ");
        if b.params.iter().collect::<HashSet<_>>().len() != b.params.len() {
            return Err(invalid(0));
        }
        for (pc, (p, op)) in b.code.iter().enumerate() {
            match op {
                Label(l) if labels.insert(*l, pc).is_some() => return Err(invalid(*p)),
                Supplied(i, _) if !optional.insert(*i) => return Err(invalid(*p)),
                Loan { alias, .. } if !aliases.insert(*alias) => return Err(invalid(*p)),
                Return(r) => {
                    let ty = *types.get(*r).ok_or_else(|| invalid(*p))?;
                    if result.replace(ty).is_some_and(|old| old != ty) {
                        return Err(invalid(*p));
                    }
                }
                _ => {}
            }
        }
        if b.params.iter().any(|r| aliases.contains(r)) {
            return Err(invalid(0));
        }
        Ok(Self {
            labels,
            optional,
            aliases,
            result,
        })
    }

    pub fn accepts(&self, b: &Body, args: &[Option<Id>], types: &[Ty], result: Ty) -> bool {
        args.len() == b.params.len()
            && self.result.is_none_or(|t| t == result)
            && args
                .iter()
                .zip(&b.params)
                .enumerate()
                .all(|(i, (arg, param))| match arg {
                    Some(id) => types.get(*param) == Some(&types[*id]),
                    None => self.optional.contains(&i),
                })
    }

    pub fn check(&self, b: &Body, types: &[Ty], slots: &[usize]) -> Res<()> {
        use Inst::*;
        let bit = |id: &Id| {
            let i = slots[*id];
            (i / 64, 1u64 << (i % 64))
        };
        let mut initial = vec![0u64; b.regs.len().div_ceil(64)];
        for (i, id) in b.params.iter().enumerate() {
            if !self.optional.contains(&i) {
                let (slot, mask) = bit(id);
                initial[slot] |= mask;
            }
        }
        // At a join, a slot is usable only if every incoming path provides
        // it. A loop back edge can only remove bits from an existing state.
        let mut inputs = HashMap::from([(0, initial)]);
        let mut pending = BTreeSet::from([0]);
        while let Some(start) = pending.pop_first() {
            let mut state = inputs[&start].clone();
            let mut edge = |pc: usize, state: &[u64]| {
                if let Some(old) = inputs.get_mut(&pc) {
                    let mut changed = false;
                    for (word, incoming) in old.iter_mut().zip(state) {
                        changed |= *word & incoming != *word;
                        *word &= incoming;
                    }
                    if !changed {
                        return;
                    }
                } else {
                    inputs.insert(pc, state.to_vec());
                }
                pending.insert(pc);
            };
            let mut pc = start;
            loop {
                let Some((p, inst)) = b.code.get(pc) else {
                    return Err(err(
                        b.code.last().map_or(0, |x| x.0),
                        9004,
                        "کار بې ځوابه ختم شو",
                    ));
                };
                let invalid = || err(*p, 9004, "په دې لاره قيمت نشته");
                let live = |id: &Id| {
                    let (i, mask) = bit(id);
                    state[i] & mask != 0
                };
                let value = |id: &Id| !self.aliases.contains(id) && live(id);
                match inst {
                    Label(_) if pc != start => {
                        edge(pc, &state);
                        break;
                    }
                    Label(_) => {}
                    Jump(l) => {
                        edge(self.labels[l], &state);
                        break;
                    }
                    False(r, l) => {
                        if !value(r) {
                            return Err(invalid());
                        }
                        edge(self.labels[l], &state);
                    }
                    Supplied(i, l) => {
                        let (slot, mask) = bit(&b.params[*i]);
                        state[slot] |= mask;
                        edge(self.labels[l], &state);
                        state[slot] &= !mask;
                    }
                    Return(r) => {
                        if !value(r) {
                            return Err(invalid());
                        }
                        break;
                    }
                    Trap => break,
                    Loan { root, alias, .. } => {
                        if !value(root) {
                            return Err(invalid());
                        }
                        let (slot, mask) = bit(alias);
                        state[slot] |= mask;
                    }
                    Through(alias) => {
                        if !self.aliases.contains(alias) || !live(alias) {
                            return Err(invalid());
                        }
                    }
                    Drop(id) => {
                        // Cleanup also covers partially initialized branches.
                        let (slot, mask) = bit(id);
                        state[slot] &= !mask;
                    }
                    Set(dst, op) => {
                        let valid = match op {
                            Op::Literal(_) => true,
                            Op::Read(id, _) | Op::Unary(_, id) => value(id),
                            Op::Binary(_, a, b) | Op::Index(a, b) => value(a) && value(b),
                            Op::Call(_, v) | Op::Spawn(_, v) => v.iter().flatten().all(value),
                            Op::Apply(_, v, env) => {
                                v.iter().all(value) && env.is_none_or(|(id, _)| value(&id))
                            }
                            // The REPL explicitly serializes a moved slot as
                            // a tombstone. It still needs a live output path.
                            Op::Builtin("snapshot", v) => {
                                matches!(v.as_slice(),[path,id] if value(path) && types[*path]==TEXT && !self.aliases.contains(id) && types[*dst]==UNIT)
                            }
                            Op::Array(v)
                            | Op::Record(_, v)
                            | Op::Foreign(_, v)
                            | Op::Format(v)
                            | Op::Builtin(_, v) => v.iter().all(value),
                        };
                        if !valid || self.aliases.contains(dst) {
                            return Err(invalid());
                        }
                        if let Op::Read(id, true) = op
                            && types[*id] & OWNED != Ty::EMPTY
                        {
                            let (slot, mask) = bit(id);
                            state[slot] &= !mask;
                        }
                        let (slot, mask) = bit(dst);
                        state[slot] |= mask;
                    }
                }
                pc += 1;
            }
        }
        Ok(())
    }
}
