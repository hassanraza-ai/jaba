//! Nominal types are resolved before function signatures. A tag identifies a
//! variant within its own type, never across two unrelated declarations.
use super::*;
use std::rc::Rc;

#[derive(Default)]
pub(super) struct Registry {
    names: BTreeMap<String, Ty>,
    defs: BTreeMap<Ty, Rc<Definition>>,
}
impl Registry {
    pub fn register(&mut self, d: Definition) -> Res<Ty> {
        if let Some(old) = self.names.get(&d.name) {
            return Err(
                err(d.p, 1004, format!("قسم «{}» تکرار شوے دے", d.name)).related(self.defs[old].p)
            );
        }
        let t = Ty::nominal(self.defs.len())
            .ok_or_else(|| err(d.p, 4010, "په يو فايل کښې ډېر قسمونه دي"))?;
        self.names.insert(d.name.clone(), t);
        self.defs.insert(t, Rc::new(d));
        Ok(t)
    }
    pub fn resolve(&self, p: usize, n: &str) -> Res<Ty> {
        let ty = if let Some(inner) = n.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            let value = self.resolve(p, inner)?;
            if value & ELEMENT == Ty::EMPTY {
                return Err(types::invalid_element(p));
            }
            value.array()
        } else if let Some(n) = n.strip_prefix('@') {
            self.names.get(n).copied().unwrap_or_default()
        } else {
            named(n)
        };
        if ty == Ty::EMPTY {
            Err(err(
                p,
                2001,
                format!("ناپېژندلے قسم «{}»", n.trim_start_matches('@')),
            ))
        } else {
            Ok(ty)
        }
    }
    pub fn annotation(&self, p: usize, n: Option<&str>, default: Ty) -> Res<Ty> {
        n.map_or(Ok(default), |s| self.resolve(p, s))
    }
    pub fn prepare(&mut self, defs: &[Definition]) -> Res<()> {
        for d in defs {
            self.register(d.clone())?;
        }
        let mut dependencies = BTreeMap::new();
        for d in defs {
            let mut contains = Ty::EMPTY;
            let mut names = BTreeMap::new();
            let mut check = |p: usize, n: &str, types: &[String]| -> Res<()> {
                if let Some(old) = names.insert(n.to_owned(), p) {
                    return Err(
                        err(p, 1005, format!("«{n}» په دې قسم کښې دوه ځله راغلے دے")).related(old),
                    );
                }
                for ty in types {
                    let resolved = self.resolve(p, ty)?;
                    contains |= resolved.leaves() & NOMINAL;
                    if resolved & VALUE == Ty::EMPTY {
                        return Err(err(p, 2005, "د قيمت قسم وليکه"));
                    }
                }
                Ok(())
            };
            match &d.kind {
                Kind::Record(fields) => {
                    for f in fields {
                        if d.name.starts_with(CALLABLE) && f.ty == "unit" {
                            continue;
                        }
                        check(f.p, &f.name, std::slice::from_ref(&f.ty))?
                    }
                }
                Kind::Enum(variants) => {
                    for v in variants {
                        check(v.p, &v.name, &v.payload)?
                    }
                }
            }
            dependencies.insert(self.names[&d.name], contains);
        }
        // Recursive field layouts need a distinct indirection contract.
        // Bound the drop depth of immutable aggregates in this version.
        let mut done = Ty::EMPTY;
        while !dependencies.is_empty() {
            let before = done;
            dependencies.retain(|key, deps| {
                if *deps & !done == Ty::EMPTY {
                    done |= *key;
                    false
                } else {
                    true
                }
            });
            if before == done {
                let d = &self.defs[dependencies.first_key_value().unwrap().0];
                return Err(err(d.p, 4011, "په دې نسخه کښې تکراري جوړښت نشته"));
            }
        }
        Ok(())
    }
    pub fn definition(&self, p: usize, ty: Ty) -> Res<Rc<Definition>> {
        self.defs.get(&ty).cloned().ok_or_else(|| {
            err(p, 2020, "دلته د جوړښت يا انتخاب قسم پکار دے").hint("په نوم پسې د قسم نوم وليکه")
        })
    }
    pub fn lookup(&self, n: &str) -> Option<Ty> {
        self.names.get(n).copied()
    }
}
impl Lower<'_, '_> {
    pub(super) fn construct(
        &mut self,
        p: usize,
        ty: Ty,
        case: Option<&str>,
        args: &[(Option<String>, E)],
    ) -> Res<Id> {
        let d = self.w.registry.definition(p, ty)?;
        let display = self.w.types.show(ty);
        let bad = || {
            err(p, 2021, format!("د «{display}» قيمتونه سم نه دي"))
                .related(d.p)
                .hint("د قيمتونو نومونه او شمېر وګوره")
        };
        let mut ids = vec![None; args.len()];
        let tag = match (&d.kind, case) {
            (Kind::Record(fields), None) => {
                if fields.len() != args.len() {
                    return Err(bad());
                }
                let mut keyed = false;
                for (i, (key, e)) in args.iter().enumerate() {
                    let idx = if let Some(n) = key {
                        keyed = true;
                        fields.iter().position(|f| &f.name == n).ok_or_else(bad)?
                    } else if keyed {
                        return Err(bad());
                    } else {
                        i
                    };
                    if ids[idx].is_some() {
                        return Err(bad());
                    }
                    let f = &fields[idx];
                    let expected = self.w.registry.resolve(f.p, &f.ty)?;
                    let r = self.expr_as(e, true, expected)?;
                    if key.is_some()
                        && let Some(index) = &mut self.w.index
                        && let Some(&at) = self.w.labels.get(&e.0)
                    {
                        index.fields.entry(f.name_at).or_default().insert(at);
                    }
                    self.req(r, expected, e.0)?;
                    ids[idx] = Some(r);
                }
                0
            }
            (Kind::Enum(variants), Some(name)) => {
                let (tag, variant) = variants
                    .iter()
                    .enumerate()
                    .find(|(_, v)| v.name == name)
                    .ok_or_else(|| {
                        err(p, 2022, format!("په «{}» کښې «{name}» نشته", d.name)).related(d.p)
                    })?;
                if args.len() != variant.payload.len() {
                    return Err(bad());
                }
                for (i, ((key, e), t)) in args.iter().zip(&variant.payload).enumerate() {
                    if key.is_some() {
                        return Err(bad());
                    }
                    let expected = self.w.registry.resolve(variant.p, t)?;
                    let r = self.expr_as(e, true, expected)?;
                    self.req(r, expected, e.0)?;
                    ids[i] = Some(r);
                }
                tag
            }
            _ => return Err(bad()),
        };
        let values = ids
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or_else(bad)?;
        Ok(self.set(p, ty, Op::Record(tag, values)))
    }
    pub(super) fn field(&mut self, p: usize, r: Id, i: usize, ty: Ty) -> Id {
        let index = self.lit(p, Lit::Int(i as i64));
        self.set(p, ty, Op::Builtin("field", vec![r, index]))
    }
    pub(super) fn member(
        &mut self,
        p: usize,
        base: &E,
        name: &str,
        args: Option<&Args>,
        take: bool,
    ) -> Res<Id> {
        if let X::Name(n) = &base.1 {
            if !self
                .scopes
                .iter()
                .any(|s| s.locals.contains_key(n) || s.constants.contains_key(n))
            {
                if let Some(ty) = self.w.registry.lookup(n) {
                    return self.construct(p, ty, Some(name), args.map_or(&[], Vec::as_slice));
                }
            }
        }
        let h = self.held.len();
        let r = self.expr(base, false)?;
        let d = self.w.registry.definition(p, self.w.types.domain[r])?;
        if let Some(args) = args {
            let n = format!("{}.{name}", d.name);
            let result = self.call(p, &n, args, Some(r), ANY)?;
            self.held.truncate(h);
            return Ok(result);
        }
        let Kind::Record(fields) = &d.kind else {
            return Err(err(p, 2023, "د انتخاب قيمت په «وګوره» کښې راواخله"));
        };
        let (idx, f) = fields
            .iter()
            .enumerate()
            .find(|(_, f)| f.name == name)
            .ok_or_else(|| {
                err(
                    p,
                    2024,
                    format!(
                        "په «{}» کښې «{name}» نشته",
                        self.w.types.show(self.w.types.domain[r])
                    ),
                )
                .related(d.p)
            })?;
        let own_method = self
            .w
            .sigs
            .get(self.fn_id)
            .is_some_and(|s| s.f.name.split_once('.').is_some_and(|(n, _)| n == d.name));
        if !f.public && !own_method {
            return Err(err(p, 2025, format!("«{name}» پټ دے"))
                .related(f.p)
                .hint("د جوړښت کار وکاروه يا «ښکاره» ورسره وليکه"));
        }
        if let Some(index) = &mut self.w.index {
            index.fields.entry(f.name_at).or_default().insert(p);
        }
        let ty = self.w.registry.resolve(f.p, &f.ty)?;
        let value = self.field(p, r, idx, ty);
        if take {
            self.protect(value, p)
        }
        Ok(value)
    }
    pub(super) fn matching(&mut self, p: usize, e: &E, arms: &[Arm]) -> Res<bool> {
        let value = self.expr(e, false)?;
        let d = self.w.registry.definition(p, self.w.types.domain[value])?;
        let Kind::Enum(cases) = &d.kind else {
            return Err(err(p, 2026, "«وګوره» ته د انتخاب قيمت ورکړه"));
        };
        let mut seen = BTreeMap::new();
        let mut order = vec![];
        for a in arms {
            let invalid =
                || err(a.p, 2027, format!("«{}» د «{}» برخه نه ده", a.case, d.name)).related(d.p);
            if a.qualifier.as_deref().is_some_and(|n| n != d.name) {
                return Err(invalid());
            }
            let tag = cases
                .iter()
                .position(|v| v.name == a.case)
                .ok_or_else(invalid)?;
            if let Some(old) = seen.insert(tag, a.p) {
                return Err(err(a.p, 2028, format!("«{}» بيا راغلے دے", a.case)).related(old));
            }
            if cases[tag].payload.len() != a.names.len() {
                return Err(err(
                    a.p,
                    2029,
                    format!("«{}» ته {} نومونه وليکه", a.case, cases[tag].payload.len()),
                )
                .related(cases[tag].p));
            }
            order.push(tag);
        }
        let missing: Vec<_> = cases
            .iter()
            .enumerate()
            .filter(|(i, _)| !seen.contains_key(i))
            .map(|(_, v)| v.name.as_str())
            .collect();
        if !missing.is_empty() {
            return Err(
                err(p, 2030, format!("دا برخې پاتې دي — {}", missing.join("، ")))
                    .related(d.p)
                    .hint("په «وګوره» کښې د هرې برخې دپاره يوه څانګه وليکه"),
            );
        }
        let which = self.set(p, INT, Op::Builtin("tag", vec![value]));
        let end = self.label();
        let mut returns = true;
        for (idx, (a, tag)) in arms.iter().zip(order).enumerate() {
            let next = self.label();
            if idx + 1 < arms.len() {
                let expected = self.lit(a.p, Lit::Int(tag as i64));
                let test = self.set(a.p, BOOL, Op::Binary("==", which, expected));
                self.emit(a.p, False(test, next));
            }
            let start = self.temps.len();
            self.scopes.push(Scope::default());
            for (i, ((pos, n), t)) in a.names.iter().zip(&cases[tag].payload).enumerate() {
                let ty = self.w.registry.resolve(*pos, t)?;
                let field = self.field(*pos, value, i, ty);
                self.bind(*pos, n, field, false, true)?;
            }
            returns &= self.block(&a.body, false)?;
            self.cleanup(self.scopes.len() - 1);
            self.scopes.pop();
            self.flush(start);
            self.emit(a.p, Jump(end));
            self.emit(a.p, Label(next));
        }
        self.emit(p, Label(end));
        Ok(returns)
    }
}

impl Registry {
    pub(super) fn key(&self, p: usize, t: Ty) -> Res<String> {
        Ok(match t {
            UNIT => "unit".into(),
            LOCK => "lock".into(),
            CHANNEL => "channel".into(),
            DICT => "dictionary".into(),
            INT => "int".into(),
            DECIMAL => "decimal".into(),
            TEXT => "text".into(),
            BOOL => "bool".into(),
            CHAR => "char".into(),
            t if t.is_concrete() && t & ARRAY != Ty::EMPTY => {
                format!("[{}]", self.key(p, t.element())?)
            }
            _ => format!("@{}", self.definition(p, t)?.name),
        })
    }
    pub fn wrapper(&mut self, p: usize, ok: Ty, error: Option<Ty>) -> Res<Ty> {
        let d = Definition::outcome(
            p,
            self.key(p, ok)?,
            error.map(|ty| self.key(p, ty)).transpose()?,
        );
        if let Some(t) = self.lookup(&d.name) {
            Ok(t)
        } else {
            self.register(d)
        }
    }
    pub(super) fn dictionary(&self, ty: Ty) -> Option<(Ty, Ty)> {
        if ty == DICT {
            return Some((TEXT, INT));
        }
        let d = self.defs.get(&ty)?;
        if !d.name.starts_with("قاموس![") {
            return None;
        }
        let Kind::Record(fields) = &d.kind else {
            return None;
        };
        let [k, v] = fields.as_slice() else {
            return None;
        };
        Some((
            self.resolve(d.p, &k.ty).ok()?,
            self.resolve(d.p, &v.ty).ok()?,
        ))
    }
    pub(super) fn set_item(&self, ty: Ty) -> Option<Ty> {
        let d = self.defs.get(&ty)?;
        if !d.name.starts_with("ټولګه![") {
            return None;
        }
        let Kind::Record(fields) = &d.kind else {
            return None;
        };
        self.resolve(d.p, &fields.first()?.ty).ok()
    }
    pub(super) fn tuple_fields(&self, ty: Ty) -> Option<&[Field]> {
        self.defs.get(&ty)?.tuple_fields()
    }
    pub fn outcome(&self, t: Ty) -> Option<(Ty, Option<Ty>)> {
        let d = self.defs.get(&t)?;
        if !d.name.starts_with("نتيجه[") && !d.name.starts_with("امکان[") {
            return None;
        }
        let Kind::Enum(v) = &d.kind else { return None };
        let get = |n: &String| self.resolve(d.p, n).ok();
        Some((get(&v[0].payload[0])?, v[1].payload.first().and_then(get)))
    }
}
