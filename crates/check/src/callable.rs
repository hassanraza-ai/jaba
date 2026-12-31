//! Function values hold a compiler-assigned target number, never a native
//! address. Generate a shared checked dispatcher for each used signature.
//! Its ordinary IR calls are visible to recursion and lock-effect analysis.
use super::*;
use std::collections::BTreeSet;

#[derive(Default)]
pub(super) struct Functions {
    // Local callback binding to each captured root and its loan marker.
    pub(super) borrowed: BTreeMap<Id, Vec<(Id, Id)>>,
    targets: BTreeMap<Ty, BTreeSet<usize>>,
    indices: BTreeMap<(Ty, Option<usize>), usize>,
    pending: Vec<Dispatch>,
}
struct Dispatch {
    p: usize,
    signature: Ty,
    inputs: Vec<Ty>,
    result: Ty,
    library: bool,
}

impl Types {
    pub(super) fn callable(&self, ty: Ty) -> Option<(&Ty, &[Ty])> {
        if self.names.get(&ty)?.as_str() != CALLABLE {
            return None;
        }
        self.arguments.get(&ty)?.split_last()
    }
}

impl Lower<'_, '_> {
    pub(super) fn local_name(&self, name: &str) -> bool {
        self.scopes
            .iter()
            .rev()
            .any(|s| s.locals.contains_key(name) || s.constants.contains_key(name))
    }

    pub(super) fn function_value(
        &mut self,
        p: usize,
        k: usize,
        expected: Ty,
        captures: Vec<Id>,
    ) -> Res<Id> {
        let sig = &self.w.sigs[k];
        let declared = sig.f.p;
        if let Some(param) = sig.f.params.iter().find(|a| a.owns) {
            return Err(err(p, 2052, "د دې کار قيمت انتقال غواړي")
                .related(param.p)
                .hint("د قرض اخيستونکي کار نوم وليکه"));
        }
        let mut slots = sig.args[captures.len()..].to_vec();
        slots.push(sig.result);
        if self.w.types.callable(expected).is_some() {
            let want = self.w.types.arguments[&expected].clone();
            if slots.len() != want.len() {
                return Err(err(p, 2008, "د کار د قيمتونو شمېر وګوره").related(declared));
            }
            for (&id, ty) in slots.iter().zip(want) {
                self.req(id, ty, p)?;
            }
        }
        let mut types = Vec::with_capacity(slots.len());
        let mut args = Vec::with_capacity(slots.len());
        for id in slots {
            if self.w.types.domain[id] == NUMBER {
                self.req(id, INT, p)?;
            }
            let ty = self.w.types.domain[id];
            if !ty.is_concrete() || matches!(ty, TASK | GUARD) {
                return Err(err(p, 2053, "د کار قسم معلوم نه شو")
                    .related(declared)
                    .hint("د کار د قيمتونو او نتيجې قسمونه وليکه"));
            }
            args.push(self.w.registry.key(p, ty)?);
            types.push(ty);
        }
        let app = TypeApplication {
            p,
            name: CALLABLE.into(),
            args,
        };
        let key = app.key()?;
        let name = &key[1..];
        let ty = if let Some(t) = self.w.registry.lookup(name) {
            t
        } else {
            let t = self
                .w
                .registry
                .register(Definition::structural(p, name.into(), app.args))?;
            self.w.types.names.insert(t, app.name);
            self.w.types.arguments.insert(t, types);
            t
        };
        self.w.functions.targets.entry(ty).or_default().insert(k);
        Ok(self.set(p, ty, Op::Record(k, captures)))
    }

    pub(super) fn invoke(&mut self, p: usize, n: &str, args: &Args) -> Res<Id> {
        let callee = self.callback(p, n)?;
        let ty = self.w.types.domain[callee];
        let (&result, params) = self
            .w
            .types
            .callable(ty)
            .ok_or_else(|| err(p, 2007, "دا نوم کار نه دے").hint("بل نوم ورکړه"))?;
        if args.len() != params.len() || args.iter().any(|(key, _)| key.is_some()) {
            return Err(err(
                p,
                2008,
                format!("د نومونو نه بغېر {} قيمتونه وليکه", params.len()),
            )
            .hint(self.w.types.show(ty)));
        }
        let mut values = vec![callee];
        for ((_, e), want) in args.iter().zip(params.to_vec()) {
            let id = self.expr_as(e, false, want)?;
            self.req(id, want, e.0)?;
            values.push(id);
        }
        Ok(self.dispatch(p, values, result, None))
    }

    pub(super) fn dispatch(
        &mut self,
        p: usize,
        values: Vec<Id>,
        result: Ty,
        operation: Option<usize>,
    ) -> Id {
        let signature = self.w.types.domain[values[0]];
        let key = (signature, operation);
        let f = &mut self.w.functions;
        let index = *f.indices.entry(key).or_insert_with(|| {
            let index = self.w.sigs.len() + 1 + f.pending.len();
            let inputs = values.iter().map(|&v| self.w.types.domain[v]).collect();
            f.pending.push(Dispatch {
                p,
                signature,
                inputs,
                result,
                library: operation.is_some(),
            });
            index
        });
        self.w.calls[self.fn_id].push(index);
        self.set(
            p,
            result,
            Op::Call(index, values.into_iter().map(Some).collect()),
        )
    }
}

// Build after all function bodies. Forward references and targets appearing
// only in later modules must be included in the same effect checks.
pub(super) fn finish(w: &mut World<'_>, bodies: &mut Vec<Body>) {
    for d in std::mem::take(&mut w.functions.pending) {
        let p = d.p;
        let targets = w
            .functions
            .targets
            .get(&d.signature)
            .cloned()
            .unwrap_or_default();
        let index = bodies.len();
        w.calls.push(targets.iter().copied().collect());
        let result = w.types.new_var(p, d.result);
        let mut l = Lower::new(w, index, result);
        l.body.regs.push(result);
        for ty in d.inputs {
            let id = l.reg(p, ty);
            l.body.params.push(id);
        }
        let tag = l.set(p, INT, Op::Builtin("tag", vec![l.body.params[0]]));
        for k in targets {
            let target = l.lit(p, Lit::Int(k as i64));
            let matched = l.set(p, BOOL, Op::Binary("==", tag, target));
            let next = l.label();
            l.emit(p, False(matched, next));
            let env = l.body.params[0];
            let arity = l.w.types.arguments[&d.signature].len() - 1;
            let bound = l.w.sigs[k].args.len() - arity;
            let call = if d.library {
                Op::Apply(
                    k,
                    l.body.params[1..].to_vec(),
                    (bound > 0).then_some((env, bound)),
                )
            } else {
                let mut inputs = Vec::new();
                for i in 0..bound {
                    let ty = l.w.types.domain[l.w.sigs[k].args[i]];
                    inputs.push(Some(l.field(p, env, i, ty)));
                }
                inputs.extend(l.body.params[1..].iter().copied().map(Some));
                Op::Call(k, inputs)
            };
            l.emit(p, Set(result, call));
            l.emit(p, Return(result));
            l.emit(p, Label(next));
        }
        l.emit(p, Trap);
        bodies.push(l.body);
    }
}

pub(super) fn escape(p: usize) -> Error {
    err(p, 2055, "قرض لرونکے کار يوازې دلته چلولے شې").hint("د ساتلو دپاره نقل يا انتقال وکاروه")
}

impl Lower<'_, '_> {
    pub(super) fn is_closure(&self, n: &str) -> bool {
        n == "کار"
            && !self.local_name(n)
            && !self.w.names.contains_key(n)
            && self.w.registry.lookup(n).is_none()
    }

    // Binding a prefix of a named function creates a closure. An explicitly
    // borrowed environment can be created only by a fresh local binding.
    pub(super) fn capture(
        &mut self,
        p: usize,
        args: &Args,
        expected: Ty,
        mut loans: Option<&mut Vec<(Id, Id)>>,
    ) -> Res<Id> {
        let bad = || err(p, 2054, "د کار نوم او قيمتونه وليکه").hint("کار(f، قرض(x))");
        let [(None, E(_, X::Name(name))), values @ ..] = args.as_slice() else {
            return Err(bad());
        };
        if self.local_name(name) || values.is_empty() {
            return Err(bad());
        }
        let k = *self.w.names.get(name).ok_or_else(bad)?;
        if values.len() > self.w.sigs[k].args.len() {
            return Err(bad());
        }
        let mut fields = Vec::with_capacity(values.len());
        for (i, (label, e)) in values.iter().enumerate() {
            let X::Call(mode, items) = &e.1 else {
                return Err(bad());
            };
            let [(None, x)] = items.as_slice() else {
                return Err(bad());
            };
            if label.is_some()
                || self.local_name(mode)
                || self.w.names.contains_key(mode)
                || self.w.registry.lookup(mode).is_some()
            {
                return Err(bad());
            }
            let slot = self.w.sigs[k].args[i];
            let want = self.w.types.domain[slot];
            let field = match mode.as_str() {
                "قرض" => {
                    let loans = loans.as_deref_mut().ok_or_else(|| escape(e.0))?;
                    let X::Name(n) = &x.1 else {
                        return Err(bad());
                    };
                    let b = self
                        .scopes
                        .iter()
                        .rev()
                        .find_map(|scope| {
                            if scope.constants.contains_key(n) {
                                Some(None)
                            } else {
                                scope.locals.get(n).map(Some)
                            }
                        })
                        .flatten()
                        .cloned()
                        .ok_or_else(bad)?;
                    if b.root.is_some() {
                        return Err(bad());
                    }
                    let value = self.expr_as(x, false, want)?;
                    let alias = self.reg(x.0, want);
                    self.same(alias, b.id, x.0)?;
                    self.emit(
                        x.0,
                        Loan {
                            root: b.id,
                            alias,
                            exclusive: false,
                        },
                    );
                    loans.push((b.id, alias));
                    value
                }
                "انتقال" => self.expr_as(x, true, want)?,
                "نقل" => self.expr(e, true)?,
                _ => return Err(bad()),
            };
            self.same(slot, field, x.0)?;
            let ty = self.w.types.domain[field];
            if !ty.is_concrete() || matches!(ty, UNIT | TASK | GUARD | LOCK | CHANNEL) {
                return Err(bad());
            }
            fields.push(field);
        }
        self.function_value(p, k, expected, fields)
    }

    // A loan is used at each invocation, including a synchronous catalog
    // callback. Ordinary value reads cannot make that environment escape.
    pub(super) fn callback(&mut self, p: usize, n: &str) -> Res<Id> {
        for scope in self.scopes.iter().rev() {
            if scope.constants.contains_key(n) {
                break;
            }
            if let Some(b) = scope.locals.get(n) {
                let id = b.id;
                let Some(loans) = self.w.functions.borrowed.get(&id).cloned() else {
                    break;
                };
                if let Some(ix) = &mut self.w.index {
                    ix.locals.entry(id).or_default().push((p, n.to_owned()));
                }
                for (root, alias) in loans {
                    self.held.push(root);
                    self.emit(p, Through(alias));
                }
                return Ok(self.set(p, self.w.types.domain[id], Op::Read(id, false)));
            }
        }
        self.expr(&E(p, X::Name(n.to_owned())), false)
    }
}
