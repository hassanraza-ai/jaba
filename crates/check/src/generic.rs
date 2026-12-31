//! Verify trait contracts before lowering. Create one ordinary function for
//! each requested type tuple. A work queue handles recursive calls without
//! recursing on the compiler stack.
use super::*;
use std::collections::{BTreeSet, VecDeque};

type Subst = BTreeMap<String, String>;
#[derive(Default)]
struct Expand<'a> {
    records: BTreeMap<&'a str, &'a Definition>,
    applications: BTreeMap<&'a str, &'a TypeApplication>,
    instances: BTreeMap<String, TypeApplication>,
    expanding: BTreeSet<String>,
    depth: usize,
    templates: BTreeMap<&'a str, &'a Function>,
    implementations: BTreeSet<(&'a str, &'a str)>,
    types: BTreeSet<String>,
    wrappers: BTreeMap<String, &'a Definition>,
    concrete: BTreeMap<String, Definition>,
    seen: BTreeSet<String>,
    todo: VecDeque<(Function, Subst)>,
}

pub(super) fn expand(ast: &Ast) -> Res<Ast> {
    let mut cx = Expand {
        applications: ast
            .applications
            .iter()
            .map(|(k, a)| (k.as_str(), a))
            .collect(),
        ..Default::default()
    };
    let mut out = Ast {
        foreign: ast.foreign.clone(),
        source_starts: ast.source_starts.clone(),
        top: ast.top.clone(),
        ..Default::default()
    };
    let mut traits = BTreeMap::new();
    for d in &ast.defs {
        if d.name.contains('[') {
            cx.wrappers.insert(format!("@{}", d.name), d);
        } else {
            if !cx.types.insert(d.name.clone()) {
                return Err(err(d.p, 1004, format!("قسم «{}» تکرار شوے دے", d.name)));
            }
            if d.generics.is_empty() {
                out.defs.push(d.clone());
            } else {
                cx.records.insert(&d.name, d);
            }
        }
    }
    let mut names = BTreeSet::new();
    for f in &ast.funcs {
        if !names.insert(&f.name) {
            return Err(err(f.p, 1002, "د کار نوم تکرار شوے دے"));
        }
        if cx.records.contains_key(f.name.as_str()) {
            return Err(err(f.p, 1004, "دا نوم د قسم دپاره استعمال شوے دے"));
        }
        if f.generics.is_empty() {
            cx.todo.push_back((f.clone(), Subst::new()));
        } else {
            if f.name == "شروع" || cx.types.contains(&f.name) {
                return Err(err(f.p, 2040, "د عمومي کار دپاره بل نوم وليکه"));
            }
            cx.templates.insert(&f.name, f);
        }
    }
    for t in &ast.traits {
        if traits.insert(&t.name, t).is_some() || cx.types.contains(&t.name) {
            return Err(err(t.p, 2040, "د خاصيت نوم تکرار شوے دے"));
        }
        let mut methods = BTreeSet::new();
        for f in &t.methods {
            if !methods.insert(&f.name) {
                return Err(err(f.p, 2040, "د خاصيت کار تکرار شوے دے"));
            }
        }
    }
    for params in cx
        .templates
        .values()
        .map(|f| &f.generics)
        .chain(cx.records.values().map(|d| &d.generics))
    {
        let mut vars = BTreeSet::new();
        for v in params {
            if !vars.insert(&v.name) || cx.types.contains(&v.name) {
                return Err(err(v.p, 2040, "د قسم دپاره بل نوم وليکه"));
            }
            if let Some(t) = &v.bound {
                if !traits.contains_key(t) {
                    return Err(err(v.p, 2041, format!("ناپېژندلے خاصيت «{t}»")));
                }
            }
        }
    }
    for imp in &ast.implementations {
        let t = traits
            .get(&imp.contract)
            .ok_or_else(|| err(imp.p, 2041, "ناپېژندلے خاصيت"))?;
        if !cx.types.contains(&imp.target) {
            return Err(err(imp.p, 2001, "ناپېژندلے قسم"));
        }
        if !cx.implementations.insert((&imp.contract, &imp.target)) {
            return Err(err(imp.p, 2042, "دا خاصيت مخکې عملي شوے دے"));
        }
        let mut missing: BTreeMap<_, _> = t.methods.iter().map(|f| (&f.name, f)).collect();
        for f in &imp.methods {
            let sig = missing
                .remove(&f.name)
                .ok_or_else(|| err(f.p, 2043, format!("اضافي کار «{}»", f.name)).related(t.p))?;
            if f.result != sig.result
                || f.params.len() != sig.params.len()
                || f.params
                    .iter()
                    .zip(&sig.params)
                    .any(|(a, b)| a.ty != b.ty || a.owns != b.owns || a.name != b.name)
            {
                return Err(err(f.p, 2043, "کار د خاصيت سره سمون نه خوري").related(sig.p));
            }
            let mut method = f.clone();
            method.params[0].ty = Some(format!("@{}", imp.target));
            method.name = format!("{}.{}", imp.target, method.name);
            cx.todo.push_back((method, Subst::new()));
        }
        if let Some((name, sig)) = missing.first_key_value() {
            return Err(err(imp.p, 2044, format!("دا کار پاتې دے «{name}»")).related(sig.p));
        }
    }
    for d in &mut out.defs {
        cx.fields(d, &Subst::new())?;
    }
    // Keep concrete wrappers used by declarations outside generic functions.
    for name in cx.wrappers.keys().cloned().collect::<Vec<_>>() {
        if cx.known(&name) {
            cx.ty(&name, &Subst::new())?;
        }
    }
    for t in &ast.traits {
        for f in &t.methods {
            for ty in f.params.iter().flat_map(|a| a.ty.as_ref()).chain(&f.result) {
                if ty != "unit" && !cx.known(ty) {
                    return Err(err(f.p, 2001, format!("ناپېژندلے قسم «{ty}»")));
                }
            }
        }
    }
    cx.block(&mut out.top, &Subst::new(), None, false)?;
    while let Some((mut f, subst)) = cx.todo.pop_front() {
        for a in &mut f.params {
            if let Some(t) = &mut a.ty {
                *t = cx.ty(t, &subst)?;
            }
            if let Some(e) = &mut a.default {
                cx.contextual(e, &subst, a.ty.as_deref())?;
            }
        }
        if let Some(t) = &mut f.result {
            *t = cx.ty(t, &subst)?;
        }
        cx.block(&mut f.body, &subst, f.result.as_deref(), true)?;
        out.funcs.push(f)
    }
    out.funcs.sort_by_key(|f| f.p);
    out.applications = cx.instances;
    out.defs.extend(cx.concrete.into_values());
    Ok(out)
}

impl Expand<'_> {
    fn known(&self, s: &str) -> bool {
        if self.concrete.contains_key(s) {
            return true;
        }
        if let Some(d) = self.wrappers.get(s) {
            if let Some(fields) = d.tuple_fields() {
                return fields.iter().all(|f| self.known(&f.ty));
            }
            if let Kind::Enum(v) = &d.kind {
                return v.iter().flat_map(|x| &x.payload).all(|ty| self.known(ty));
            }
        }
        if let Some(inner) = s.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            return self.known(inner);
        }
        if let Some(n) = s.strip_prefix('@') {
            return self.types.contains(n) && !self.records.contains_key(n);
        }
        named(s) & VALUE != Ty::EMPTY
    }
    fn ty(&mut self, s: &str, vars: &Subst) -> Res<String> {
        if let Some(ty) = vars.get(s) {
            return Ok(ty.clone());
        }
        if let Some(a) = self.applications.get(s).copied() {
            if a.name == CALLABLE {
                let args = a
                    .args
                    .iter()
                    .map(|s| self.ty(s, vars))
                    .collect::<Res<Vec<_>>>()?;
                let app = TypeApplication {
                    p: a.p,
                    name: a.name.clone(),
                    args,
                };
                return self.structural(app);
            }
            if matches!(a.name.as_str(), "قاموس" | "ټولګه") {
                if self.depth >= 32 {
                    return Err(err(a.p, 4012, "د قسم جوړښت ډېر ژور دے"));
                }
                self.depth += 1;
                let code = self.collection(a, vars)?;
                self.depth -= 1;
                return Ok(code);
            }
            return self.record(a.p, &a.name, &a.args, vars);
        }
        if let Some(d) = self.wrappers.get(s).copied() {
            if let Some(fields) = d.tuple_fields() {
                let types = fields
                    .iter()
                    .map(|f| self.ty(&f.ty, vars))
                    .collect::<Res<_>>()?;
                let d = Definition::tuple(d.p, types)?;
                let key = format!("@{}", d.name);
                self.concrete.entry(key.clone()).or_insert(d);
                return Ok(key);
            }
            let Kind::Enum(v) = &d.kind else {
                unreachable!()
            };
            let ok = self.ty(&v[0].payload[0], vars)?;
            let error = v[1].payload.first().map(|s| self.ty(s, vars)).transpose()?;
            // Recursive specialization may double a wrapper at every step.
            if ok.len() + error.as_ref().map_or(0, String::len) > 8192 {
                return Err(err(d.p, 4012, "د عمومي قسم جوړښت ډېر لوے دے"));
            }
            let d = Definition::outcome(d.p, ok, error);
            let key = format!("@{}", d.name);
            self.concrete.entry(key.clone()).or_insert(d);
            return Ok(key);
        }
        if let Some(inner) = s.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            let inner = self.ty(inner, vars)?;
            return Ok(format!("[{inner}]"));
        }
        Ok(s.to_owned())
    }
    fn arguments(
        &mut self,
        p: usize,
        declaration: usize,
        params: &[TypeParam],
        types: &[String],
        vars: &Subst,
    ) -> Res<(Subst, Vec<String>)> {
        if params.len() != types.len() {
            return Err(err(p, 2045, format!("{} قسمونه وليکه", params.len())).related(declaration));
        }
        let mut subst = Subst::new();
        let mut concrete = vec![];
        for (var, ty) in params.iter().zip(types) {
            let t = self.ty(ty, vars)?;
            if !self.known(&t) {
                return Err(err(
                    p,
                    2001,
                    format!("ناپېژندلے قسم «{}»", t.trim_start_matches('@')),
                ));
            }
            if let Some(bound) = &var.bound {
                let target = t.trim_start_matches('@');
                if !self.implementations.contains(&(bound.as_str(), target)) {
                    return Err(
                        err(p, 2046, format!("«{target}» دا خاصيت نه لري «{bound}»"))
                            .related(var.p)
                            .hint(format!("عملي_کړه {bound} د {target}")),
                    );
                }
            }
            subst.insert(format!("@{}", var.name), t.clone());
            concrete.push(t);
        }
        Ok((subst, concrete))
    }

    fn fields(&mut self, d: &mut Definition, vars: &Subst) -> Res<()> {
        match &mut d.kind {
            Kind::Record(fields) => {
                for field in fields {
                    field.ty = self.ty(&field.ty, vars)?;
                }
            }
            Kind::Enum(variants) => {
                for ty in variants.iter_mut().flat_map(|v| &mut v.payload) {
                    *ty = self.ty(ty, vars)?;
                }
            }
        }
        Ok(())
    }

    fn collection(&mut self, a: &TypeApplication, vars: &Subst) -> Res<String> {
        let p = a.p;
        let map = a.name == "قاموس";
        if a.args.len() != if map { 2 } else { 1 } {
            return Err(err(p, 2045, "د قسمونو شمېر وګوره").hint(if map {
                "قاموس[ليک، پوره شمېره]"
            } else {
                "ټولګه[ليک]"
            }));
        }
        let key = self.ty(&a.args[0], vars)?;
        if named(&key) & SCALAR == Ty::EMPTY {
            return Err(err(p, 2050, "د کيلۍ يا د ټولګې دپاره ساده قسم وليکه")
                .hint("ليک، شمېره، حرف يا هو_نه"));
        }
        let mut args = vec![key];
        if map {
            let value = self.ty(&a.args[1], vars)?;
            if matches!(value.as_str(), "lock" | "channel" | "unit") {
                return Err(err(p, 2051, "دا قيمت په قاموس کښې نه شي راتلے"));
            }
            if args[0] == "text" && value == "int" {
                return Ok("dictionary".into());
            }
            args.push(value);
        }
        let app = TypeApplication {
            p,
            name: a.name.clone(),
            args,
        };
        self.structural(app)
    }

    fn structural(&mut self, app: TypeApplication) -> Res<String> {
        let p = app.p;
        let code = app.key()?;
        if !self.concrete.contains_key(&code) {
            // The private slots describe dependencies for layout validation.
            // Construction stays internal to the compiler or standard library.
            let d = Definition::structural(p, code[1..].to_owned(), app.args.clone());
            self.concrete.insert(code.clone(), d);
            self.instances.insert(code.clone(), app);
        }
        Ok(code)
    }

    fn record(&mut self, p: usize, n: &str, types: &[String], vars: &Subst) -> Res<String> {
        let d = self
            .records
            .get(n)
            .copied()
            .ok_or_else(|| err(p, 2045, format!("«{n}» عمومي جوړښت نه دے")))?;
        // Resolve arguments before entering the layout. Box[Box[T]] is finite,
        // but a field mentioning its own template has no finite inline layout.
        if self.depth >= 32 {
            return Err(err(p, 4012, "ډېر عمومي جوړښتونه دي"));
        }
        self.depth += 1;
        let (subst, args) = self.arguments(p, d.p, &d.generics, types, vars)?;
        self.depth -= 1;
        let application = TypeApplication {
            p,
            name: n.into(),
            args,
        };
        let key = application.key()?;
        if self.concrete.contains_key(&key) {
            return Ok(key);
        }
        if !self.expanding.insert(n.into()) {
            return Err(err(p, 4011, "تکراري جوړښت نشته").related(d.p));
        }
        if self.instances.len() >= 112 {
            return Err(err(p, 4012, "ډېر عمومي جوړښتونه دي"));
        }
        let mut instance = d.clone();
        instance.generics.clear();
        instance.name = key[1..].to_string();
        self.depth += 1;
        self.fields(&mut instance, &subst)?;
        self.depth -= 1;
        self.expanding.remove(n);
        self.concrete.insert(key.clone(), instance);
        self.instances.insert(key.clone(), application);
        Ok(key)
    }

    fn request(&mut self, p: usize, n: &str, types: &[String], vars: &Subst) -> Res<String> {
        let f = self
            .templates
            .get(n)
            .copied()
            .ok_or_else(|| err(p, 2045, format!("«{n}» عمومي کار نه دے")))?;
        let (subst, concrete) = self.arguments(p, f.p, &f.generics, types, vars)?;
        let key = format!("{n}[{}]", concrete.join(","));
        if self.seen.insert(key.clone()) {
            if self.seen.len() > 256 {
                return Err(err(p, 4012, "ډېر عمومي کارونه دي"));
            }
            let mut instance = f.clone();
            instance.generics.clear();
            instance.name = key.clone();
            self.todo.push_back((instance, subst));
        }
        Ok(key)
    }
    // Use only declared result structure as evidence. Never select a type
    // from the first element of a literal or guess a missing parameter.
    fn match_result(
        &self,
        form: &str,
        want: &str,
        params: &[TypeParam],
        found: &mut Subst,
    ) -> bool {
        if let Some(n) = form.strip_prefix('@') {
            if params.iter().any(|v| v.name == n) {
                return found
                    .entry(form.to_owned())
                    .or_insert_with(|| want.to_owned())
                    == want;
            }
        }
        if let Some(a) = form.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            return want
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .is_some_and(|b| self.match_result(a, b, params, found));
        }
        if let Some(a) = self.applications.get(form) {
            return self.instances.get(want).is_some_and(|b| {
                a.name == b.name
                    && a.args.len() == b.args.len()
                    && a.args
                        .iter()
                        .zip(&b.args)
                        .all(|(x, y)| self.match_result(x, y, params, found))
            });
        }
        if let Some(a) = self.wrappers.get(form) {
            let Some(b) = self.concrete.get(want) else {
                return false;
            };
            return match (&a.kind, &b.kind) {
                (Kind::Record(xs), Kind::Record(ys)) if b.tuple_fields().is_some() => {
                    xs.len() == ys.len()
                        && xs
                            .iter()
                            .zip(ys)
                            .all(|(x, y)| self.match_result(&x.ty, &y.ty, params, found))
                }
                (Kind::Enum(xs), Kind::Enum(ys)) => {
                    xs.len() == ys.len()
                        && xs.iter().zip(ys).all(|(x, y)| {
                            x.name == y.name
                                && x.payload.len() == y.payload.len()
                                && x.payload
                                    .iter()
                                    .zip(&y.payload)
                                    .all(|(a, b)| self.match_result(a, b, params, found))
                        })
                }
                _ => false,
            };
        }
        form == want
    }

    fn inferred(&self, name: &str, want: &str) -> Option<Vec<String>> {
        if self.records.contains_key(name) {
            let app = self.instances.get(want)?;
            return (app.name == name).then(|| app.args.clone());
        }
        let f = self.templates.get(name)?;
        let mut found = Subst::new();
        if !self.match_result(f.result.as_deref()?, want, &f.generics, &mut found) {
            return None;
        }
        f.generics
            .iter()
            .map(|v| found.remove(&format!("@{}", v.name)))
            .collect()
    }

    fn contextual(&mut self, e: &mut E, vars: &Subst, expected: Option<&str>) -> Res<()> {
        if let (Some(want), X::Call(n, _)) = (expected, &mut e.1) {
            if let Some(types) = self.inferred(n, want) {
                // These arguments have already been resolved in the caller.
                // Keep explicit specialization's bound checks and cache keys.
                *n = if self.records.contains_key(n.as_str()) {
                    self.record(e.0, n, &types, &Subst::new())?[1..].to_owned()
                } else {
                    self.request(e.0, n, &types, &Subst::new())?
                };
            }
        }
        self.expr(e, vars)
    }
    fn expr(&mut self, E(p, x): &mut E, vars: &Subst) -> Res<()> {
        if let X::Specialize(n, types, args) = x {
            let name = if self.records.contains_key(n.as_str()) {
                self.record(*p, n, types, vars)?[1..].to_owned()
            } else {
                self.request(*p, n, types, vars)?
            };
            *x = X::Call(name, std::mem::take(args));
        }
        match x {
            X::Call(n, args) => {
                if self.records.contains_key(n.as_str()) {
                    return Err(err(*p, 2045, "د جوړښت قسمونه په قوسونو کښې وليکه")
                        .hint(format!("{n}[ليک](...)")));
                }
                if self.templates.contains_key(n.as_str()) {
                    return Err(err(*p, 2045, "د کار قسمونه په قوسونو کښې وليکه")
                        .hint(format!("{n}[ليک](...)")));
                }
                for (_, e) in args {
                    self.expr(e, vars)?
                }
            }
            X::Array(v) | X::Tuple(v) | X::Format(v) => {
                for e in v {
                    self.expr(e, vars)?
                }
            }
            X::Member(e, _, args) => {
                self.expr(e, vars)?;
                for (_, a) in args.iter_mut().flatten() {
                    self.expr(a, vars)?
                }
            }
            X::Unary(_, e) => self.expr(e, vars)?,
            X::Binary(_, a, b) | X::Index(a, b) => {
                self.expr(a, vars)?;
                self.expr(b, vars)?
            }
            _ => (),
        }
        Ok(())
    }
    fn block(&mut self, b: &mut Block, vars: &Subst, result: Option<&str>, tail: bool) -> Res<()> {
        let len = b.len();
        for (i, S(_, s)) in b.iter_mut().enumerate() {
            match s {
                St::Bind(_, _, t, e) => {
                    if let Some(t) = t {
                        *t = self.ty(t, vars)?
                    }
                    self.contextual(e, vars, t.as_deref())?
                }
                St::Ret(Some(e)) => self.contextual(e, vars, result)?,
                St::Expr(e) if tail && i + 1 == len => self.contextual(e, vars, result)?,
                St::Unpack(_, e) | St::Expr(e) => self.expr(e, vars)?,
                St::If(e, a, b) => {
                    self.expr(e, vars)?;
                    self.block(a, vars, result, false)?;
                    self.block(b, vars, result, false)?
                }
                St::Match(e, arms) => {
                    self.expr(e, vars)?;
                    for arm in arms {
                        if let Some(guard) = &mut arm.guard {
                            self.expr(guard, vars)?;
                        }
                        self.block(&mut arm.body, vars, result, false)?
                    }
                }
                St::While(e, b) | St::For(_, e, b) | St::Lock(_, e, b) => {
                    self.expr(e, vars)?;
                    self.block(b, vars, result, false)?
                }
                St::Range(a, c, b) => {
                    self.expr(a, vars)?;
                    self.expr(c, vars)?;
                    self.block(b, vars, result, false)?
                }
                St::Ret(None) | St::Break | St::Continue => (),
            }
        }
        Ok(())
    }
}
