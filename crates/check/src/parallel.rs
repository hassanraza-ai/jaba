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
                    // Reuse argument ordering, ownership transfers and inference.
                    // Replace the final invocation with a scheduled invocation.
                    let id = self.call(*at, name, params, None)?;
                    self.req(id, INT, p)
                        .map_err(|_| err(p, 3101, "د کار نتيجه پوره شمېره پکار ده"))?;
                    let Some((_, Set(_, Op::Call(k, inputs)))) = self.body.code.pop() else {
                        return Err(invalid());
                    };
                    self.temps.pop();
                    for &arg in inputs.iter().flatten() {
                        self.req(arg, SCALAR | ARRAY | CHANNEL, p)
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
