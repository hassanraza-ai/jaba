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
            MapKey | MapValue | MapKeys | SetOf | Item | Items => {
                return Err(err(p, 2006, "د ټولګې يا قاموس قسم وليکه"));
            }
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
        expected: Ty,
    ) -> Res<Id> {
        let spec = jaba_catalog::ENTRIES
            .get(index)
            .ok_or_else(|| err(p, 1001, "کار نشته"))?;
        if args.len() != spec.args.len() || args.iter().any(|(k, _)| k.is_some()) {
            return Err(err(p, 2008, "د کتابتون د کار قيمتونه وګوره").hint(spec.signature()));
        }
        let mut inputs = vec![self.lit(p, Lit::Int(index as i64))];
        if matches!(spec.module, "قاموس" | "ټولګه") {
            let ty = if spec.module == "قاموس" {
                self.dictionary_call(p, spec.op, args, expected, &mut inputs)?
            } else {
                self.set_call(p, spec.op, args, expected, &mut inputs)?
            };
            while inputs.len() < 5 {
                inputs.push(self.lit(p, Lit::Unit));
            }
            return Ok(self.set(p, ty, Op::Builtin("standard", inputs)));
        }
        use jaba_catalog::Shape::*;
        for ((_, e), ty) in args.iter().zip(spec.args) {
            if matches!(ty, Predicate | Unary | Binary | CompareFn) {
                let invalid =
                    || err(e.0, 2036, "د کار قيمتونه او نتيجه وګوره").hint(spec.signature());
                let X::Name(n) = &e.1 else {
                    return Err(invalid());
                };
                let expected = if matches!(ty, Binary | CompareFn) {
                    2
                } else {
                    1
                };
                let result = if matches!(ty, Predicate | CompareFn) {
                    BOOL
                } else {
                    INT
                };
                if self.local_name(n) {
                    let callback = self.callback(e.0, n)?;
                    let (&ret, params) = self
                        .w
                        .types
                        .callable(self.w.types.domain[callback])
                        .ok_or_else(invalid)?;
                    if ret != result || params.len() != expected || params.iter().any(|&t| t != INT)
                    {
                        return Err(invalid());
                    }
                    if inputs.len() == 2 {
                        inputs.push(self.lit(p, Lit::Unit));
                    }
                    inputs.insert(0, callback);
                    let t = self.shape(p, spec.result)?;
                    return Ok(self.dispatch(p, inputs, t, Some(index)));
                }
                let k = *self.w.names.get(n).ok_or_else(invalid)?;
                if self.w.sigs[k].args.len() != expected {
                    return Err(invalid());
                }
                for id in self.w.sigs[k].args.clone() {
                    self.req(id, INT, e.0).map_err(|_| invalid())?
                }
                self.req(self.w.sigs[k].result, result, e.0)
                    .map_err(|_| invalid())?;
                self.w.calls[self.fn_id].push(k);
                if inputs.len() == 2 {
                    inputs.push(self.lit(p, Lit::Unit))
                }
                let t = self.shape(p, spec.result)?;
                return Ok(self.set(p, t, Op::Apply(k, inputs, None)));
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

impl Lower<'_, '_> {
    fn set_call(
        &mut self,
        p: usize,
        op: jaba_catalog::Operation,
        args: &[(Option<String>, E)],
        expected: Ty,
        inputs: &mut Vec<Id>,
    ) -> Res<Ty> {
        use jaba_catalog::Operation::*;
        let invalid = || err(p, 2003, "د ټولګې قسم وګوره").hint("ټولګه[ليک]");
        if op == SetNew {
            return self
                .w
                .registry
                .set_item(expected)
                .map(|_| expected)
                .ok_or_else(|| {
                    err(p, 2006, "د ټولګې قسم وليکه").hint("نومونه: ټولګه[ليک] = ټولګه.نوے()")
                });
        }
        let first = self.expr_as(&args[0].1, false, expected)?;
        inputs.push(first);
        let ty = self.w.types.domain[first];
        let (set, item) = if let Some(item) = self.w.registry.set_item(ty) {
            (ty, item)
        } else if matches!(op, Member | Union | Intersect | Difference) {
            // Keep the v0.6 integer array overloads.
            self.req(first, INT.array(), args[0].1.0)?;
            (INT.array(), INT)
        } else {
            return Err(invalid());
        };
        if op == SetItems {
            return Ok(item.array());
        }
        let want = if matches!(op, Member | SetAdd | SetRemove) {
            item
        } else {
            set
        };
        let e = &args[1].1;
        let value = self.expr_as(e, false, want)?;
        self.req(value, want, e.0)?;
        inputs.push(value);
        Ok(if op == Member { BOOL } else { set })
    }

    fn dictionary_call(
        &mut self,
        p: usize,
        op: jaba_catalog::Operation,
        args: &[(Option<String>, E)],
        expected: Ty,
        inputs: &mut Vec<Id>,
    ) -> Res<Ty> {
        use jaba_catalog::Operation::*;
        // Empty literals use their expected type. Bare dictionaries preserve
        // the original text-to-integer contract.
        let default = if self.w.registry.dictionary(expected).is_some() {
            expected
        } else {
            DICT
        };
        if op == DictNew {
            return Ok(default);
        }
        let map = self.expr_as(&args[0].1, false, default)?;
        let mut ty = self.w.types.domain[map];
        if !ty.is_concrete() {
            self.req(map, default, args[0].1.0)?;
            ty = default;
        }
        let (key, value) = self.w.registry.dictionary(ty).ok_or_else(|| {
            err(args[0].1.0, 2003, "دلته قاموس پکار دے").hint("قاموس[ليک، پوره شمېره]")
        })?;
        inputs.push(map);
        for ((_, e), want) in args[1..].iter().zip([key, value]) {
            let id = self.expr_as(e, false, want)?;
            self.req(id, want, e.0)?;
            inputs.push(id);
        }
        match op {
            DictKeys => Ok(key.array()),
            DictGet => self.w.registry.wrapper(p, value, None),
            DictPut | DictRemove => Ok(ty),
            _ => Err(err(p, 2008, "د قاموس کار وګوره")),
        }
    }
}
