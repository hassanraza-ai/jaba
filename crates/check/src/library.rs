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
        self.req(
            a,
            if n == "ترتيب_کړه" {
                SCALAR_ARRAY
            } else {
                ARRAY
            },
            p,
        )?;
        let mut inputs = vec![a];
        let fun = if append {
            let v = self.expr_as(&args[1].1, true, self.w.types.domain[a].element())?;
            self.w.types.element(a, v, p)?;
            // The ownership check above holds the root through evaluation.
            // End the temporary read before the runtime checks uniqueness.
            self.emit(p, Drop(a));
            inputs[0] = root;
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

impl Lower<'_, '_> {
    pub(super) fn shape(&mut self, p: usize, t: jaba_catalog::Shape) -> Res<Ty> {
        use jaba_catalog::Shape::*;
        Ok(match t {
            Dictionary => DICT,
            Predicate | Unary | Binary | CompareFn => return Err(err(p, 2036, "د کار نوم وليکه")),
            Int => INT,
            Decimal => DECIMAL,
            Bool => BOOL,
            Text => TEXT,
            Ints => INT.array(),
            Texts => TEXT.array(),
            Decimals => DECIMAL.array(),
            Maybe(inner) | Checked(inner) => {
                let value = self.shape(p, *inner)?;
                self.w
                    .registry
                    .wrapper(p, value, matches!(t, Checked(_)).then_some(TEXT))?
            }
        })
    }
    pub(super) fn standard(
        &mut self,
        p: usize,
        index: usize,
        args: &[(Option<String>, E)],
    ) -> Res<Id> {
        let spec = jaba_catalog::ENTRIES
            .get(index)
            .ok_or_else(|| err(p, 1001, "کار نشته"))?;
        if args.len() != spec.args.len() || args.iter().any(|(k, _)| k.is_some()) {
            return Err(err(p, 2008, "د کتابتون د کار قيمتونه وګوره").hint(spec.signature()));
        }
        let mut inputs = vec![self.lit(p, Lit::Int(index as i64))];
        use jaba_catalog::Shape::*;
        for ((_, e), ty) in args.iter().zip(spec.args) {
            if matches!(ty, Predicate | Unary | Binary | CompareFn) {
                let invalid =
                    || err(e.0, 2036, "د کار قيمتونه او نتيجه وګوره").hint(spec.signature());
                let X::Name(n) = &e.1 else {
                    return Err(invalid());
                };
                let k = *self.w.names.get(n).ok_or_else(invalid)?;
                let expected = if matches!(ty, Binary | CompareFn) {
                    2
                } else {
                    1
                };
                if self.w.sigs[k].args.len() != expected {
                    return Err(invalid());
                }
                for id in self.w.sigs[k].args.clone() {
                    self.req(id, INT, e.0).map_err(|_| invalid())?
                }
                self.req(
                    self.w.sigs[k].result,
                    if matches!(ty, Predicate | CompareFn) {
                        BOOL
                    } else {
                        INT
                    },
                    e.0,
                )
                .map_err(|_| invalid())?;
                self.w.calls[self.fn_id].push(k);
                if inputs.len() == 2 {
                    inputs.push(self.lit(p, Lit::Unit))
                }
                let t = self.shape(p, spec.result)?;
                return Ok(self.set(p, t, Op::Apply(k, inputs)));
            }
            let needed = self.shape(p, *ty)?;
            let v = self.expr_as(e, false, needed)?;
            self.req(v, needed, e.0)
                .map_err(|e| e.hint(spec.signature()))?;
            inputs.push(v)
        }
        while inputs.len() < 5 {
            inputs.push(self.lit(p, Lit::Unit))
        }
        let ty = self.shape(p, spec.result)?;
        // A separate call target for each group lets the linker drop unused
        // backends, including the bundled SQL engine.
        let group = match spec.module {
            "فايل" | "لار" | "نظام" | "TOML" | "اختيارونه" => "systems",
            "JSON" | "CSV" => "formats",
            "بايټ" | "زېرمه" => "binary",
            "ډېټابېس" | "SQL" => "database",
            "شبکه" | "URL" => "network",
            "HTTP" => "web",
            "WebSocket" => "socket",
            "ازموينه" | "ریکارډ" => "quality",
            "انځور" | "هندسه" => "graphics",
            "کړکۍ" => "devices",
            "غږ" if matches!(
                spec.op,
                jaba_catalog::Operation::Play | jaba_catalog::Operation::RecordSound
            ) =>
            {
                "devices"
            }
            "غږ" => "sound",
            _ => "standard",
        };
        Ok(self.set(p, ty, Op::Builtin(group, inputs)))
    }
}
