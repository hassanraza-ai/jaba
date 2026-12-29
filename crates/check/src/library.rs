use super::*;
impl Lower<'_, '_> {
    pub(super) fn change_array(
        &mut self,
        p: usize,
        n: &str,
        args: &[(Option<String>, E)],
    ) -> Res<Id> {
        let bad = || err(p, 2008, "بدلېدونکې لړۍ او سم قيمتونه ورکړه");
        let append = n == "ورزيات_کړه";
        if args.len() != if append { 2 } else { 1 } || args.iter().any(|a| a.0.is_some()) {
            return Err(bad());
        }
        let e = &args[0].1;
        let X::Name(name) = &e.1 else {
            return Err(bad());
        };
        let mut binding = None;
        for scope in self.scopes.iter().rev() {
            if scope.constants.contains_key(name) {
                break;
            }
            if let Some(b) = scope.locals.get(name) {
                binding = Some(b.clone());
                break;
            }
        }
        let b = binding.ok_or_else(bad)?;
        if !b.mutable {
            return Err(err(p, 2009, "لړۍ نه بدلېږي")
                .related(self.w.types.at[b.id])
                .hint(format!("بدلېدونکی {name} = ...")));
        }
        let root = b.root.unwrap_or(b.id);
        if self.held.contains(&root) {
            return Err(err(p, 3003, "دا لړۍ لا په قرض ده"));
        }
        let a = self.expr(e, false)?;
        self.req(a, ARRAY, p)?;
        let mut inputs = vec![a];
        let fun = if append {
            let v = self.expr(&args[1].1, true)?;
            self.w.types.element(a, v, p)?;
            inputs.push(v);
            "append"
        } else if n == "ترتيب_کړه" {
            "sorted"
        } else {
            "reversed"
        };
        let next = self.set(p, ARRAY, Op::Builtin(fun, inputs));
        self.same(a, next, p)?;
        if b.root.is_some() {
            self.emit(p, Through(b.id))
        }
        self.assign(p, root, next)?;
        Ok(self.lit(p, Lit::Unit))
    }
}
