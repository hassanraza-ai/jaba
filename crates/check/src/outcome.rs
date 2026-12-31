use super::*;

impl World<'_> {
    pub(super) fn wrapper(&mut self, p: usize, ok: Ty, error: Option<Ty>) -> Res<Ty> {
        let ty = self.registry.wrapper(p, ok, error)?;
        self.types.describe_outcome(ty, ok, error);
        Ok(ty)
    }
}

impl Lower<'_, '_> {
    pub(super) fn expr_as(&mut self, e: &E, take: bool, expected: Ty) -> Res<Id> {
        let p = e.0;
        let (n, args) = match &e.1 {
            X::Call(n, args) => (n.as_str(), args.as_slice()),
            X::Name(n) if n == "نشته" => (n.as_str(), &[][..]),
            _ => return self.ordinary(e, take, expected),
        };
        if !matches!(
            n,
            "کامياب" | "غلطي" | "شته" | "نشته" | "کوشش_وکړه" | "ناکام"
        ) || self.w.names.contains_key(n)
            || self
                .scopes
                .iter()
                .any(|s| s.locals.contains_key(n) || s.constants.contains_key(n))
        {
            return self.ordinary(e, take, expected);
        }
        if args.len() != usize::from(n != "نشته") || args.iter().any(|(k, _)| k.is_some()) {
            return Err(err(p, 2008, "د قيمتونو شمېر وګوره"));
        }
        if n == "کوشش_وکړه" {
            return self.propagate(p, &args[0].1);
        }
        let failure = matches!(n, "غلطي" | "ناکام" | "نشته");
        let result = matches!(n, "کامياب" | "غلطي" | "ناکام");
        let shape = self.w.registry.outcome(expected);
        let ambiguous =
            || err(p, 2031, "د نتيجې يا امکان قسم وليکه").hint("لکه x: امکان[ليک] = نشته");
        let (ty, ids) = if let Some((ok, reason)) = shape {
            if reason.is_some() != result {
                return Err(err(p, 2032, "امکان او نتيجه جلا قسمونه دي"));
            }
            let mut ids = vec![];
            if let Some(want) = if failure { reason } else { Some(ok) } {
                let value = self.expr_as(&args[0].1, true, want)?;
                self.req(value, want, args[0].1.0)
                    .map_err(|d| d.related(p))?;
                ids.push(value);
            }
            (expected, ids)
        } else {
            if failure {
                return Err(ambiguous());
            }
            let value = self.expr(&args[0].1, true)?;
            let ok = self.w.types.domain[value];
            if !ok.is_concrete() || ok == UNIT {
                return Err(ambiguous());
            }
            let wrapper = self.w.wrapper(p, ok, result.then_some(TEXT))?;
            (wrapper, vec![value])
        };
        Ok(self.set(p, ty, Op::Record(usize::from(failure), ids)))
    }

    fn propagate(&mut self, p: usize, expr: &E) -> Res<Id> {
        let target = self.w.types.domain[self.result];
        let bad = || {
            err(
                p,
                2033,
                "کوشش_وکړه د يو شان نتيجې يا امکان په کار کښې وکاروه",
            )
            .hint("د کار د واپس کېدونکي قيمت قسم وليکه يا وګوره وکاروه")
        };
        let (_, want) = self.w.registry.outcome(target).ok_or_else(bad)?;
        let value = self.expr(expr, true)?;
        let (ok, reason) = self
            .w
            .registry
            .outcome(self.w.types.domain[value])
            .ok_or_else(bad)?;
        if reason != want {
            return Err(bad());
        }
        let tag = self.set(p, INT, Op::Builtin("tag", vec![value]));
        let zero = self.lit(p, Lit::Int(0));
        let failure = self.set(p, BOOL, Op::Binary("!=", tag, zero));
        let success = self.label();
        self.emit(p, False(failure, success));
        let mut ids = vec![];
        if let Some(t) = reason {
            ids.push(self.set(p, t, Op::Builtin("field", vec![value, zero])));
        }
        let early = self.set(p, target, Op::Record(1, ids));
        self.emit(p, Return(early));
        self.emit(p, Label(success));
        Ok(self.set(p, ok, Op::Builtin("field", vec![value, zero])))
    }
}
