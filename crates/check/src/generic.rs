//! Verify trait contracts before lowering. Create one ordinary function for
//! each requested type tuple. A work queue handles recursive calls without
//! recursing on the compiler stack.
use super::*;
use std::collections::{BTreeSet, VecDeque};

type Subst = BTreeMap<String, String>;
#[derive(Default)]
struct Expand<'a> {
    templates: BTreeMap<&'a str, &'a Function>,
    implementations: BTreeSet<(&'a str, &'a str)>,
    types: BTreeSet<String>,
    wrappers: BTreeMap<String, &'a Definition>,
    concrete: BTreeMap<String, Definition>,
    seen: BTreeSet<String>,
    todo: VecDeque<(Function, Subst)>,
}

pub(super) fn expand(ast: &Ast) -> Res<Ast> {
    let mut cx = Expand::default();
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
            cx.types.insert(d.name.clone());
            out.defs.push(d.clone());
        }
    }
    let mut names = BTreeSet::new();
    for f in &ast.funcs {
        if !names.insert(&f.name) {
            return Err(err(f.p, 1002, "د کار نوم تکرار شوے دے"));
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
    for f in cx.templates.values() {
        let mut vars = BTreeSet::new();
        for v in &f.generics {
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
    cx.block(&mut out.top, &Subst::new())?;
    while let Some((mut f, subst)) = cx.todo.pop_front() {
        for a in &mut f.params {
            if let Some(t) = &mut a.ty {
                *t = cx.ty(t, &subst)?;
            }
            if let Some(e) = &mut a.default {
                cx.expr(e, &subst)?;
            }
        }
        if let Some(t) = &mut f.result {
            *t = cx.ty(t, &subst)?;
        }
        cx.block(&mut f.body, &subst)?;
        out.funcs.push(f)
    }
    out.funcs.sort_by_key(|f| f.p);
    out.defs.extend(cx.concrete.into_values());
    Ok(out)
}

impl Expand<'_> {
    fn known(&self, s: &str) -> bool {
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
            return self.types.contains(n);
        }
        named(s) & VALUE != Ty::EMPTY
    }
    fn ty(&mut self, s: &str, vars: &Subst) -> Res<String> {
        if let Some(ty) = vars.get(s) {
            return Ok(ty.clone());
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
    fn request(&mut self, p: usize, n: &str, types: &[String], vars: &Subst) -> Res<String> {
        let f = self
            .templates
            .get(n)
            .copied()
            .ok_or_else(|| err(p, 2045, format!("«{n}» عمومي کار نه دے")))?;
        if f.generics.len() != types.len() {
            return Err(err(p, 2045, format!("{} قسمونه وليکه", f.generics.len())).related(f.p));
        }
        let mut subst = Subst::new();
        let mut concrete = vec![];
        for (var, ty) in f.generics.iter().zip(types) {
            let t = self.ty(ty, vars)?;
            if !self.concrete.contains_key(&t) && !self.known(&t) {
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
    fn expr(&mut self, E(p, x): &mut E, vars: &Subst) -> Res<()> {
        if let X::Specialize(n, types, args) = x {
            let name = self.request(*p, n, types, vars)?;
            *x = X::Call(name, std::mem::take(args));
        }
        match x {
            X::Call(n, args) => {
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
    fn block(&mut self, b: &mut Block, vars: &Subst) -> Res<()> {
        for S(_, s) in b {
            match s {
                St::Bind(_, _, t, e) => {
                    if let Some(t) = t {
                        *t = self.ty(t, vars)?
                    }
                    self.expr(e, vars)?
                }
                St::Unpack(_, e) | St::Expr(e) | St::Ret(Some(e)) => self.expr(e, vars)?,
                St::If(e, a, b) => {
                    self.expr(e, vars)?;
                    self.block(a, vars)?;
                    self.block(b, vars)?
                }
                St::Match(e, arms) => {
                    self.expr(e, vars)?;
                    for arm in arms {
                        self.block(&mut arm.body, vars)?
                    }
                }
                St::While(e, b) | St::For(_, e, b) | St::Lock(_, e, b) => {
                    self.expr(e, vars)?;
                    self.block(b, vars)?
                }
                St::Range(a, c, b) => {
                    self.expr(a, vars)?;
                    self.expr(c, vars)?;
                    self.block(b, vars)?
                }
                St::Ret(None) | St::Break | St::Continue => (),
            }
        }
        Ok(())
    }
}
