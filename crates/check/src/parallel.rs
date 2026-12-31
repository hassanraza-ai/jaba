use super::*;

impl Lower<'_, '_> {
    fn channel_args(&mut self, p: usize, q: &E, x: Option<&E>, ms: &E) -> Res<Vec<Id>> {
        let q = self.expr(q, false)?;
        self.req(q, CHANNEL, p)?;
        let mut args = vec![q];
        for e in x.into_iter().chain([ms]) {
            let v = self.expr(e, false)?;
            self.req(v, INT, e.0)?;
            args.push(v)
        }
        Ok(args)
    }
    pub(super) fn parallel(
        &mut self,
        p: usize,
        n: &str,
        args: &[(Option<String>, E)],
    ) -> Option<Res<Id>> {
        if !matches!(
            n,
            "بې_انتظاره"
                | "انتظار"
                | "لغوه_کړه"
                | "تم_شه"
                | "کارکوونکے"
                | "تالا"
                | "خوندي_ولوله"
                | "خوندي_وليکه"
                | "خلاص_کړه"
                | "چينل"
                | "ولېږه"
                | "واخله"
                | "بند_کړه"
        ) {
            return None;
        }
        let invalid = || err(p, 3100, format!("د «{n}» قيمتونه وګوره"));
        Some((|| {
            if args.iter().any(|(k, _)| k.is_some()) {
                return Err(invalid());
            }
            match (n, args) {
                ("بې_انتظاره", [(_, E(at, X::Call(name, params)))])
                    if self.w.names.contains_key(name) =>
                {
                    for (_, E(pos, expr)) in params {
                        if let X::Name(n) = expr
                            && let Some(binding) =
                                self.scopes.iter().rev().find_map(|s| s.locals.get(n))
                            && binding.root.is_some()
                            && binding.mutable
                        {
                            return Err(err(*pos, 3108, "د ليکلو حواله د بل کار سره مه شريکوه")
                                .related(self.w.types.at[binding.id])
                                .hint("تالا يا چينل وکاروه"));
                        }
                    }
                    // Reuse argument ordering, ownership transfers and inference.
                    // Replace the final invocation with a scheduled invocation.
                    let id = self.call(*at, name, params, None, ANY)?;
                    self.req(id, INT, p)
                        .map_err(|_| err(p, 3101, "د کار نتيجه پوره شمېره پکار ده"))?;
                    let Some((_, Set(_, Op::Call(k, inputs)))) = self.body.code.pop() else {
                        return Err(invalid());
                    };
                    self.temps.pop();
                    for &arg in inputs.iter().flatten() {
                        self.req(arg, SCALAR | SCALAR_ARRAY | CHANNEL | LOCK, p)
                            .map_err(|_| err(p, 3102, "د کار دپاره خپل قيمت وليکه"))?
                    }
                    Ok(self.set(p, TASK, Op::Spawn(k, inputs)))
                }
                ("انتظار", [(_, child)] | [(_, child), _]) => {
                    let child = self.expr(child, true)?;
                    self.req(child, TASK, p)?;
                    let ms = if args.len() == 2 {
                        let id = self.expr(&args[1].1, false)?;
                        self.req(id, INT, p)?;
                        id
                    } else {
                        self.lit(p, Lit::Int(-1))
                    };
                    let result = self.w.registry.wrapper(p, INT, Some(TEXT))?;
                    Ok(self.set(p, result, Op::Builtin("await", vec![child, ms])))
                }
                ("لغوه_کړه", [(_, child)]) => {
                    let child = self.expr(child, false)?;
                    self.req(child, TASK, p)?;
                    Ok(self.set(p, BOOL, Op::Builtin("cancel", vec![child])))
                }
                ("تم_شه", [(_, ms)]) => {
                    let ms = self.expr(ms, false)?;
                    self.req(ms, INT, p)?;
                    Ok(self.set(p, UNIT, Op::Builtin("pause", vec![ms])))
                }
                ("تالا", [(_, x)]) => {
                    let n = self.expr(x, false)?;
                    self.req(n, INT, p)?;
                    Ok(self.set(p, LOCK, Op::Builtin("lock", vec![n])))
                }
                ("خوندي_ولوله" | "خلاص_کړه", [(_, e)]) | ("خوندي_وليکه", [(_, e), _]) =>
                {
                    let bad = || {
                        err(p, 3105, "د شريک قيمت دپاره تالا_کړه وکاروه")
                            .hint("تالا_کړه(counter) په_نوم guard")
                    };
                    let X::Name(name) = &e.1 else {
                        return Err(bad());
                    };
                    let binding = self
                        .scopes
                        .iter()
                        .rev()
                        .find_map(|s| s.locals.get(name))
                        .ok_or_else(bad)?;
                    if self.w.types.domain[binding.id] != GUARD {
                        return Err(bad().related(self.w.types.at[binding.id]));
                    }
                    let id = self.set(p, GUARD, Op::Read(binding.id, n == "خلاص_کړه"));
                    match n {
                        "خوندي_ولوله" => {
                            Ok(self.set(p, INT, Op::Builtin("locked_read", vec![id])))
                        }
                        "خلاص_کړه" => Ok(self.set(p, UNIT, Op::Builtin("unlock", vec![id]))),
                        _ => {
                            let value = self.expr(&args[1].1, false)?;
                            self.req(value, INT, p)?;
                            Ok(self.set(p, UNIT, Op::Builtin("locked_write", vec![id, value])))
                        }
                    }
                }
                ("چينل", [(_, cap)]) => {
                    let size = self.expr(cap, false)?;
                    self.req(size, INT, p)?;
                    Ok(self.set(p, CHANNEL, Op::Builtin("channel", vec![size])))
                }
                ("ولېږه", [(_, q), (_, x), (_, ms)]) => {
                    let inputs = self.channel_args(p, q, Some(x), ms)?;
                    let result = self.w.registry.wrapper(p, BOOL, Some(TEXT))?;
                    Ok(self.set(p, result, Op::Builtin("send", inputs)))
                }
                ("واخله", [(_, q), (_, ms)]) => {
                    let inputs = self.channel_args(p, q, None, ms)?;
                    let result = self.w.registry.wrapper(p, INT, Some(TEXT))?;
                    Ok(self.set(p, result, Op::Builtin("recv", inputs)))
                }
                ("بند_کړه", [(_, q)]) => {
                    let id = self.expr(q, false)?;
                    self.req(id, CHANNEL, p)?;
                    Ok(self.set(p, BOOL, Op::Builtin("close", vec![id])))
                }
                ("کارکوونکے", []) => Ok(self.set(p, INT, Op::Builtin("worker", vec![]))),
                _ => Err(invalid()),
            }
        })())
    }
}
pub(super) fn check(bodies: &[Body], w: &World<'_>) -> Res<()> {
    guards(bodies)?;
    for sig in &w.sigs {
        if std::iter::once(&sig.result)
            .chain(&sig.args)
            .any(|&id| w.types.domain[id] == TASK)
        {
            return Err(err(sig.f.p, 3103, "کار د خپل کار نه بهر نه شي وتلے"));
        }
    }
    for b in bodies {
        for (p, inst) in &b.code {
            if let Set(_, Op::Record(_, fields)) = inst
                && fields.iter().any(|&id| w.types.domain[id] == TASK)
            {
                return Err(err(*p, 3103, "کار په جوړښت کښې مه ساته"));
            }
        }
    }
    Ok(())
}

// Summarize suspension through calls, including recursion and callbacks.
// Then walk the CFG from each acquisition to the first release on each path.
fn guards(bodies: &[Body]) -> Res<()> {
    use std::collections::{HashMap, HashSet};
    let direct = |op: &Op| {
        matches!(
            op,
            Op::Spawn(..)
                | Op::Builtin(
                    "guard"
                        | "pause"
                        | "await"
                        | "recv"
                        | "send"
                        | "devices"
                        | "network"
                        | "socket",
                    _
                )
        )
    };
    let mut incoming = vec![vec![]; bodies.len()];
    let mut suspends = vec![false; bodies.len()];
    let mut pending = vec![];
    for (i, b) in bodies.iter().enumerate() {
        for (_, inst) in &b.code {
            if let Set(_, op) = inst {
                if direct(op) && !suspends[i] {
                    suspends[i] = true;
                    pending.push(i)
                }
                if let Op::Call(k, _) | Op::Apply(k, _, _) = op {
                    incoming[*k].push(i)
                }
            }
        }
    }
    while let Some(i) = pending.pop() {
        for &k in &incoming[i] {
            if !suspends[k] {
                suspends[k] = true;
                pending.push(k)
            }
        }
    }
    for b in bodies {
        let labels: HashMap<_, _> = b
            .code
            .iter()
            .enumerate()
            .filter_map(|(pc, (_, i))| {
                if let Label(l) = i {
                    Some((*l, pc))
                } else {
                    None
                }
            })
            .collect();
        for (start, (p, inst)) in b.code.iter().enumerate() {
            let Set(guard, Op::Builtin("guard", _)) = inst else {
                continue;
            };
            let mut work = vec![start + 1];
            let mut seen = HashSet::new();
            while let Some(pc) = work.pop() {
                if !seen.insert(pc) {
                    continue;
                }
                let Some((pos, i)) = b.code.get(pc) else {
                    continue;
                };
                match i {
                    Drop(id) | Set(_, Op::Read(id, true)) if id == guard => continue,
                    Return(_) | Trap => continue,
                    Jump(l) => {
                        work.push(labels[l]);
                        continue;
                    }
                    False(_, l) | Supplied(_, l) => work.push(labels[l]),
                    Set(_, op)
                        if direct(op)
                            || matches!(op,Op::Call(k,_)|Op::Apply(k,_,_) if suspends[*k]) =>
                    {
                        return Err(err(*pos, 3106, "په تالا کښې انتظار نه شي کېدے")
                            .related(*p)
                            .hint("اول خلاص_کړه وکاروه"));
                    }
                    _ => (),
                }
                work.push(pc + 1)
            }
        }
    }
    Ok(())
}
