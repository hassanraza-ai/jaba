//! Tuples lower to immutable records. The ordered field types identify
//! the shape. Destructuring consumes its source exactly once.
use super::*;

fn arity(p: usize, expected: usize, actual: usize) -> Error {
    err(
        p,
        2048,
        format!("{expected} قيمتونه پکار دي، {actual} ورکړے شوي دي"),
    )
    .hint("د نومونو او قيمتونو شمېر يو شان کړه")
}

impl Lower<'_, '_> {
    pub(super) fn tuple(&mut self, p: usize, items: &[E], expected: Ty) -> Res<Id> {
        let reg = &self.w.registry;
        let wanted = if let Some(fields) = reg.tuple_fields(expected) {
            if fields.len() != items.len() {
                return Err(arity(p, fields.len(), items.len()));
            }
            fields
                .iter()
                .map(|f| reg.resolve(p, &f.ty))
                .collect::<Res<Vec<_>>>()?
        } else {
            vec![ANY; items.len()]
        };
        let mut ids = Vec::with_capacity(items.len());
        let mut keys = Vec::with_capacity(items.len());
        for (expr, want) in items.iter().zip(wanted) {
            let id = self.expr_as(expr, true, want)?;
            self.req(id, want, expr.0)?;
            let ty = self.w.types.domain[id];
            if !ty.is_concrete() {
                return Err(err(expr.0, 2006, "قسم معلوم نه شو").hint("د قيمت قسم وليکه"));
            }
            if ty & (UNIT | GUARD | TASK | CHANNEL | LOCK) != Ty::EMPTY {
                return Err(err(expr.0, 2047, "دا قيمت په جوړه کښې نه شي راتلے"));
            }
            keys.push(self.w.registry.key(expr.0, ty)?);
            ids.push(id);
        }
        let d = Definition::tuple(p, keys)?;
        let ty = match self.w.registry.lookup(&d.name) {
            Some(ty) => ty,
            None => {
                let ty = self.w.registry.register(d)?;
                self.w
                    .types
                    .tuples
                    .insert(ty, ids.iter().map(|&id| self.w.types.domain[id]).collect());
                ty
            }
        };
        Ok(self.set(p, ty, Op::Record(0, ids)))
    }

    pub(super) fn unpack(&mut self, pattern: &Pattern, source: Id) -> Res<()> {
        let ty = self.w.types.domain[source];
        match pattern {
            Pattern::Name(p, name) => {
                let id = self.reg(*p, ty);
                self.assign(*p, id, source)?;
                self.bind(*p, name, id, false, false)
            }
            Pattern::Tuple(p, parts) => {
                let reg = &self.w.registry;
                let fields = reg.tuple_fields(ty).ok_or_else(|| {
                    err(*p, 2047, "دلته جوړه پکار ده").hint("لکه (نوم، نمبر) = (\"حسن\"، ۱)")
                })?;
                if fields.len() != parts.len() {
                    return Err(arity(*p, parts.len(), fields.len()));
                }
                let types = fields
                    .iter()
                    .map(|f| reg.resolve(*p, &f.ty))
                    .collect::<Res<Vec<_>>>()?;
                for (i, (part, ty)) in parts.iter().zip(types).enumerate() {
                    let value = self.field(*p, source, i, ty);
                    self.unpack(part, value)?;
                }
                Ok(())
            }
        }
    }
}
