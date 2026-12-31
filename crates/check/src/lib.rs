//! Resolve lexical bindings, constrain types, then check moves on the CFG.
mod callable;
mod constant;
mod data;
mod flow;
mod generic;
mod library;
mod matching;
mod outcome;
mod parallel;
mod tuple;
mod types;
use jaba_ir::{Inst::*, *};
use jaba_source::{Error, Res, err};
use jaba_syntax::{Program as Ast, *};
use std::collections::BTreeMap;
use types::{Types, named};
#[derive(Clone)]
struct Binding {
    id: Id,
    mutable: bool,
    borrowed: bool,
    root: Option<Id>,
}
struct Sig<'a> {
    f: &'a Function,
    args: Vec<Id>,
    result: Id,
}
#[derive(Default)]
pub struct Session {
    pub locals: Vec<(String, bool, String)>,
    path: String,
    saved: BTreeMap<String, Binding>,
}
/// Source offsets grouped by the resolved local binding, only during editor analysis.
pub type LocalIndex = BTreeMap<Id, Vec<(usize, String)>>;
#[derive(Default)]
pub struct EditorIndex {
    pub locals: LocalIndex,
    /// Field declaration offset to resolved reads and named constructor labels.
    pub fields: BTreeMap<usize, std::collections::BTreeSet<usize>>,
}
pub fn check_index(ast: &Ast) -> Result<(jaba_ir::Program, EditorIndex), Vec<Error>> {
    let mut index = EditorIndex::default();
    let (ir, _) = check_internal(ast, None, Some(&mut index))?;
    Ok((ir, index))
}
struct World<'a> {
    index: Option<&'a mut EditorIndex>,
    labels: &'a BTreeMap<usize, usize>,
    session: Option<Session>,
    foreign: &'a [jaba_catalog::Foreign],
    starts: &'a [usize],
    registry: data::Registry,
    discarded: Vec<(Id, usize)>,
    bindings: std::collections::HashSet<Id>,
    pattern_failures: BTreeMap<Id, usize>,
    errors: Vec<Error>,
    types: Types,
    sigs: Vec<Sig<'a>>,
    names: BTreeMap<String, usize>,
    calls: Vec<Vec<usize>>,
    functions: callable::Functions,
    borrow_checks: Vec<(Id, usize, usize)>,
}
#[derive(Default, Clone)]
struct Scope {
    locals: BTreeMap<String, Binding>,
    constants: BTreeMap<String, Lit>,
}
struct Lower<'w, 'a> {
    w: &'w mut World<'a>,
    body: Body,
    scopes: Vec<Scope>,
    fn_id: usize,
    result: Id,
    labels: usize,
    loops: Vec<(usize, usize, usize)>,
    held: Vec<Id>,
    temps: Vec<Id>,
}
pub fn check(ast: &Ast) -> Res<jaba_ir::Program> {
    check_all(ast).map_err(|v| v.into_iter().next().unwrap())
}
pub fn check_all(ast: &Ast) -> Result<jaba_ir::Program, Vec<Error>> {
    check_internal(ast, None, None).map(|(ir, _)| ir)
}
pub fn check_session(ast: &Ast, path: String) -> Result<(jaba_ir::Program, Session), Vec<Error>> {
    check_internal(
        ast,
        Some(Session {
            path,
            ..Default::default()
        }),
        None,
    )
}
fn check_internal(
    ast: &Ast,
    session: Option<Session>,
    mut index: Option<&mut EditorIndex>,
) -> Result<(jaba_ir::Program, Session), Vec<Error>> {
    let labels = &ast.argument_labels;
    let expanded;
    let ast = if ast.traits.is_empty()
        && ast.implementations.is_empty()
        && ast.applications.is_empty()
        && ast.defs.iter().all(|d| d.generics.is_empty())
        && ast.funcs.iter().all(|f| f.generics.is_empty())
    {
        ast
    } else {
        expanded = generic::expand(ast).map_err(|e| vec![e])?;
        &expanded
    };
    let mut w = World {
        index: index.take(),
        labels,
        session,
        starts: &ast.source_starts,
        foreign: &ast.foreign,
        registry: data::Registry::default(),
        discarded: vec![],
        bindings: Default::default(),
        pattern_failures: Default::default(),
        errors: vec![],
        types: Types::default(),
        sigs: vec![],
        names: BTreeMap::new(),
        calls: vec![vec![]; ast.funcs.len() + 1],
        functions: Default::default(),
        borrow_checks: vec![],
    };
    let result = lower(ast, &mut w);
    if w.errors.is_empty() {
        let mut ir = result.map_err(|e| vec![e])?;
        if let Some(mut session) = w.session {
            session
                .prepare(&mut ir, ast.funcs.len())
                .map_err(|e| vec![e])?;
            Ok((ir, session))
        } else {
            Ok((ir, Session::default()))
        }
    } else {
        if let Err(e) = result {
            w.errors.push(e)
        }
        Err(w.errors)
    }
}
fn lower<'a>(ast: &'a Ast, w: &mut World<'a>) -> Res<jaba_ir::Program> {
    w.registry.prepare(&ast.defs)?;
    for d in &ast.defs {
        if let Some(ty) = w.registry.lookup(&d.name) {
            if let Some((ok, reason)) = w.registry.outcome(ty) {
                w.types.describe_outcome(ty, ok, reason);
                continue;
            }
            if let Some(fields) = d.tuple_fields() {
                let types = fields
                    .iter()
                    .map(|f| w.registry.resolve(f.p, &f.ty))
                    .collect::<Res<_>>()?;
                w.types.tuples.insert(ty, types);
                continue;
            }
            let name = if let Some(a) = ast.applications.get(&format!("@{}", d.name)) {
                let args = a
                    .args
                    .iter()
                    .map(|arg| w.registry.resolve(a.p, arg))
                    .collect::<Res<_>>()?;
                w.types.arguments.insert(ty, args);
                a.name.as_str()
            } else {
                d.name.as_str()
            };
            let name = name
                .strip_prefix("__jaba_")
                .and_then(|n| n.split_once('_'))
                .map_or(name, |(_, n)| n);
            w.types.names.insert(ty, name.to_owned());
        }
    }
    for (i, f) in ast.funcs.iter().enumerate() {
        if w.registry.lookup(&f.name).is_some() {
            return Err(err(f.p, 1004, "دا نوم د قسم دپاره استعمال شوے دے"));
        }
        if w.names.insert(f.name.clone(), i).is_some() {
            return Err(err(f.p, 1002, "د کار نوم تکرار شوے دے"));
        }
        let mut args = vec![];
        let mut optional = false;
        for a in &f.params {
            if optional && a.default.is_none() {
                return Err(err(a.p, 2004, "ضروري قيمتونه اول وليکه"));
            }
            optional = a.default.is_some();
            let t = w.registry.annotation(a.p, a.ty.as_deref(), VALUE)?;
            if t & VALUE == Ty::EMPTY {
                return Err(err(a.p, 2005, "ناسم قسم"));
            }
            args.push(w.types.new_var(a.p, t))
        }
        let result = w
            .types
            .new_var(f.p, w.registry.annotation(f.p, f.result.as_deref(), ANY)?);
        w.sigs.push(Sig { f, args, result })
    }
    let mut entry = w.names.get("شروع").copied();
    let first = ast
        .top
        .iter()
        .find(|s| !matches!(&s.1,St::Bind(_,k,_,_) if k=="ټاکلے"));
    if let Some(i) = entry {
        let sig = &w.sigs[i];
        let p = sig.f.p;
        if !sig.args.is_empty() {
            return Err(err(p, 2011, "شروع ته قيمت مه ورکوه"));
        }
        if let Some(s) = first {
            return Err(err(s.0, 2012, "د پيل دوه ځايونه دي")
                .related(p)
                .hint("دا کرښه شروع ته يوسه"));
        }
        w.types.require(sig.result, UNIT, p)?;
    }
    let mut globals: BTreeMap<String, (usize, Lit)> = BTreeMap::new();
    for S(p, st) in &ast.top {
        if let St::Bind(n, k, t, e) = st {
            if k == "ټاکلے" {
                let value = constant::eval(e, &|k| globals.get(k).map(|(_, v)| v.clone()))?;
                if t.as_ref().is_some_and(|t| named(t) != value.ty())
                    || globals.insert(n.clone(), (*p, value)).is_some()
                    || w.names.contains_key(n)
                {
                    return Err(err(*p, 2010, "د ثابت نوم يا قسم سم نه دے"));
                }
            }
        }
    }
    let mut ordered: Vec<_> = globals.into_iter().collect();
    ordered.sort_unstable_by_key(|(_, (p, _))| *p);
    let mut ordered = ordered.into_iter().peekable();
    let mut visible = BTreeMap::new();
    let mut bodies = vec![];
    for (i, f) in ast.funcs.iter().enumerate() {
        let args = w.sigs[i].args.clone();
        let result = w.sigs[i].result;
        let mut l = Lower::new(w, i, result);
        // Function declarations arrive in source order. Move the scope
        // forward so each global is added once, before its first use.
        while let Some((name, (_, v))) = ordered.next_if(|(_, (p, _))| *p < f.p) {
            visible.insert(name, v);
        }
        // Only the entry file may declare top-level constants.
        if ast.source_starts.get(1).is_some_and(|base| f.p >= *base) {
            visible.clear()
        }
        l.scopes[0].constants = visible;
        l.scopes.push(Scope::default());
        for (idx, (a, &r)) in f.params.iter().zip(&args).enumerate() {
            l.body.regs.push(r);
            l.body.params.push(r);
            if let Some(e) = &a.default {
                let label = l.label();
                l.emit(a.p, Supplied(idx, label));
                let v = l.expr_as(e, a.owns, l.w.types.domain[r])?;
                l.assign(a.p, r, v)?;
                l.flush(0);
                l.emit(a.p, Label(label));
            }
            l.bind(a.p, &a.name, r, false, !a.owns)?;
        }
        l.finish(&f.body, true)?;
        visible = std::mem::take(&mut l.scopes[0].constants);
        bodies.push(l.body);
    }
    let main = ast.funcs.len();
    if first.is_some() {
        entry = Some(main)
    }
    let u = w.types.new_var(0, UNIT);
    let mut l = Lower::new(w, main, u);
    l.finish(&ast.top, false)?;
    if let Some(session) = &mut l.w.session {
        session.saved = std::mem::take(&mut l.scopes[0].locals);
    }
    bodies.push(l.body);
    if !w.errors.is_empty() {
        return Err(w.errors.pop().unwrap());
    }
    callable::finish(w, &mut bodies);
    for (i, sig) in w.sigs.iter().enumerate() {
        if sig.f.result.is_none() || sig.f.params.iter().any(|a| a.ty.is_none()) {
            let mut stack = w.calls[i].clone();
            let mut visited = std::collections::HashSet::new();
            while let Some(j) = stack.pop() {
                if i == j {
                    return Err(err(sig.f.p, 2013, "د تکراري کار قسمونه وليکه"));
                }
                if visited.insert(j) {
                    stack.extend(&w.calls[j])
                }
            }
        }
    }
    // Preserve integer inference for unconstrained arithmetic in v0.1 code.
    for id in 0..w.types.domain.len() {
        if w.types.domain[id] == NUMBER {
            w.types.require(id, INT, w.types.at[id])?;
        }
    }
    for (i, t) in w.types.domain.iter().enumerate() {
        if !t.is_concrete() {
            return Err(err(w.types.at[i], 2006, "قسم معلوم نه شو")
                .hint("قسم وليکه، لکه عمر: پوره شمېره = 18"));
        }
    }
    for (id, p, from) in std::mem::take(&mut w.borrow_checks) {
        if w.types.domain[id] & OWNED != Ty::EMPTY {
            return Err(err(p, 3002, "قرض شوے قيمت انتقال کېدے نه شي")
                .related(from)
                .hint("د بېل قيمت دپاره نقل وکاروه"));
        }
    }
    for &(id, p) in &w.discarded {
        if w.registry.outcome(w.types.domain[id]).is_some() {
            return Err(flow::unhandled(w, id, p));
        }
    }
    parallel::check(&bodies, w)?;
    for body in &bodies {
        flow::outcomes(body, w)?;
    }
    let mut exports = vec![];
    for (index, sig) in w.sigs.iter().enumerate() {
        let f = sig.f;
        if !f.public || f.name.contains(['.', '[']) || w.starts.get(1).is_some_and(|p| f.p >= *p) {
            continue;
        }
        let name = if w.starts.is_empty() {
            f.name.clone()
        } else {
            f.name
                .strip_prefix("__jaba_0_")
                .unwrap_or(&f.name)
                .to_string()
        };
        let result = w.types.domain[sig.result];
        let (result, wrapped) = match w.registry.outcome(result) {
            Some((ok, Some(TEXT))) => (ok, 1),
            Some((ok, None)) => (ok, 2),
            _ => (result, 0),
        };
        exports.push(Export {
            name,
            index,
            result,
            wrapped,
        })
    }
    let prog = jaba_ir::Program {
        exports,
        types: std::mem::take(&mut w.types.domain),
        bodies,
        entry,
    };
    // Prefer actionable source diagnostics to the IR safety backstop.
    for b in &prog.bodies {
        flow::moves(b, &prog.types)?;
        flow::loans(b, &prog.types)?
    }
    prog.verify()?;
    Ok(prog)
}
impl<'w, 'a> Lower<'w, 'a> {
    fn new(w: &'w mut World<'a>, fn_id: usize, result: Id) -> Self {
        Self {
            w,
            fn_id,
            result,
            scopes: vec![Scope::default()],
            body: Body::default(),
            labels: 0,
            loops: vec![],
            held: vec![],
            temps: vec![],
        }
    }
    fn emit(&mut self, p: usize, i: Inst) {
        self.body.code.push((p, i))
    }
    fn reg(&mut self, p: usize, t: Ty) -> Id {
        let r = self.w.types.new_var(p, t);
        self.body.regs.push(r);
        r
    }
    fn set(&mut self, p: usize, t: Ty, op: Op) -> Id {
        let r = self.reg(p, t);
        self.temps.push(r);
        self.emit(p, Set(r, op));
        r
    }
    fn lit(&mut self, p: usize, x: Lit) -> Id {
        self.set(p, x.ty(), Op::Literal(x))
    }
    fn label(&mut self) -> usize {
        self.labels += 1;
        self.labels
    }
    fn req(&mut self, r: Id, t: Ty, p: usize) -> Res<()> {
        self.w.types.require(r, t, p)
    }
    fn same(&mut self, a: Id, b: Id, p: usize) -> Res<()> {
        self.w.types.same(a, b, p)
    }
    fn bind(&mut self, p: usize, n: &str, id: Id, mutable: bool, borrowed: bool) -> Res<()> {
        if let Some(ix) = &mut self.w.index {
            ix.locals.entry(id).or_default().push((p, n.to_owned()));
        }
        self.w.bindings.insert(id);
        self.body.locals.push((id, n.to_owned()));
        let scope = self.scopes.last_mut().unwrap();
        if scope.constants.contains_key(n)
            || scope
                .locals
                .insert(
                    n.into(),
                    Binding {
                        id,
                        mutable,
                        borrowed,
                        root: None,
                    },
                )
                .is_some()
        {
            return Err(err(p, 1003, format!("«{n}» مخکې ليکلے شوے دے")));
        }
        Ok(())
    }
    fn assign(&mut self, p: usize, r: Id, v: Id) -> Res<()> {
        self.same(r, v, p)?;
        self.emit(p, Set(r, Op::Read(v, true)));
        Ok(())
    }
    fn flush(&mut self, n: usize) {
        while self.temps.len() > n {
            let r = self.temps.pop().unwrap();
            self.emit(0, Drop(r))
        }
    }
    fn cleanup(&mut self, n: usize) {
        let v = self.scopes[n..]
            .iter()
            .flat_map(|s| s.locals.values().map(|x| x.id))
            .collect::<Vec<_>>();
        let mut v = v;
        v.sort_unstable();
        for r in v.into_iter().rev() {
            self.emit(0, Drop(r))
        }
    }
    fn protect(&mut self, r: Id, p: usize) {
        self.w.borrow_checks.push((r, p, self.w.types.at[r]))
    }
    fn expr(&mut self, e: &E, take: bool) -> Res<Id> {
        self.expr_as(e, take, ANY)
    }
    fn ordinary(&mut self, e: &E, take: bool, expected: Ty) -> Res<Id> {
        let p = e.0;
        let r = match &e.1 {
            X::Num(x) => self.lit(p, Lit::Int(*x)),
            X::Decimal(x) => self.lit(p, Lit::Decimal(*x)),
            X::Char(x) => self.lit(p, Lit::Char(*x)),
            X::Bool(x) => self.lit(p, Lit::Bool(*x)),
            X::Text(x) => self.lit(p, Lit::Text(x.as_str().into())),
            X::Name(n) => {
                for s in self.scopes.iter().rev() {
                    if let Some(v) = s.constants.get(n) {
                        return Ok(self.lit(p, v.clone()));
                    }
                    if let Some(b) = s.locals.get(n).cloned() {
                        if let Some(ix) = &mut self.w.index {
                            ix.locals.entry(b.id).or_default().push((p, n.to_owned()));
                        }
                        if self.w.types.domain[b.id] == GUARD {
                            return Err(err(p, 3104, "د تالا ساتونکے د دې ځاے نه بهر مه وړئ")
                                .related(self.w.types.at[b.id]));
                        }
                        let root = b.root.unwrap_or(b.id);
                        if self.w.functions.borrowed.contains_key(&root) {
                            return Err(callable::escape(p).related(self.w.types.at[root]));
                        }
                        if take && (b.borrowed || self.held.contains(&root)) {
                            self.protect(b.id, p)
                        }
                        if !take {
                            self.held.push(root)
                        }
                        if b.root.is_some() {
                            self.emit(p, Through(b.id))
                        }
                        let r = self.set(p, VALUE, Op::Read(root, take));
                        self.same(root, r, p)?;
                        return Ok(r);
                    }
                }
                if let Some(&target) = self.w.names.get(n) {
                    return self.function_value(p, target, expected, vec![]);
                }
                let length = n.chars().count();
                let near: Vec<_> = self
                    .scopes
                    .iter()
                    .rev()
                    .flat_map(|s| &s.locals)
                    .filter(|(k, _)| {
                        k.chars().count() == length
                            && k.chars().zip(n.chars()).filter(|(a, b)| a != b).count() == 1
                    })
                    .take(4)
                    .collect();
                let mut d = err(p, 1001, format!("«{n}» دلته نه پېژندل کېږي."));
                if let [(k, v)] = near.as_slice() {
                    d = d
                        .related(self.w.types.at[v.id])
                        .hint(format!("ستا مطلب «{k}» دے؟"));
                } else if near.is_empty() {
                    d = d.hint("لومړی نوم وليکه")
                } else {
                    d = d.hint(format!(
                        "دا نومونه وګوره — {}",
                        near.iter()
                            .map(|(k, _)| k.as_str())
                            .collect::<Vec<_>>()
                            .join("، ")
                    ))
                }
                return Err(d);
            }
            X::Unary(op, x) => {
                let a = self.expr(x, false)?;
                let t = if *op == "!" { BOOL } else { NUMBER };
                self.req(a, t, p)?;
                let r = self.set(p, t, Op::Unary(op, a));
                self.same(a, r, p)?;
                r
            }
            X::Binary(op, x, y) => {
                let a = self.expr(x, false)?;
                if matches!(*op, "&&" | "||") {
                    self.req(a, BOOL, p)?;
                    let end = self.label();
                    let r = self.set(p, BOOL, Op::Read(a, false));
                    let test = if *op == "||" {
                        self.set(p, BOOL, Op::Unary("!", a))
                    } else {
                        a
                    };
                    self.emit(p, False(test, end));
                    let b = self.expr(y, false)?;
                    self.req(b, BOOL, p)?;
                    self.assign(p, r, b)?;
                    self.emit(p, Label(end));
                    r
                } else {
                    let b = self.expr(y, false)?;
                    let typ = if matches!(*op, "==" | "!=") {
                        self.req(a, SCALAR, p)?;
                        self.same(a, b, p)?;
                        BOOL
                    } else {
                        self.req(a, NUMBER, p)?;
                        if *op == "**" {
                            self.req(b, INT, p)?;
                        } else {
                            self.same(a, b, p)?;
                        }
                        if matches!(*op, "<" | ">" | "<=" | ">=") {
                            BOOL
                        } else {
                            NUMBER
                        }
                    };
                    let r = self.set(p, typ, Op::Binary(op, a, b));
                    if typ == NUMBER {
                        self.same(a, r, p)?
                    }
                    r
                }
            }
            X::Tuple(items) => self.tuple(p, items, expected)?,
            X::Format(v) | X::Array(v) => {
                let fmt = matches!(e.1, X::Format(_));
                let mut ids = vec![];
                let item = if !fmt && expected.is_concrete() && expected & ARRAY != Ty::EMPTY {
                    expected.element()
                } else {
                    ANY
                };
                for x in v {
                    let a = self.expr_as(x, !fmt, item)?;
                    if fmt {
                        self.req(a, SCALAR, x.0)?;
                    }
                    ids.push(a)
                }
                if fmt {
                    self.set(p, TEXT, Op::Format(ids))
                } else {
                    let r = self.set(p, ARRAY, Op::Array(ids.clone()));
                    for (x, expr) in ids.into_iter().zip(v) {
                        self.w.types.element(r, x, expr.0).map_err(|error| {
                            if error.code == 2003 {
                                error
                                    .related(v[0].0)
                                    .hint("په يوه لړۍ کښې د يو قسم قيمتونه وليکه")
                            } else {
                                error
                            }
                        })?
                    }
                    r
                }
            }
            X::Index(a, b) => {
                let a = self.expr(a, false)?;
                if let Some(fields) = self.w.registry.tuple_fields(self.w.types.domain[a]) {
                    let index = match b.1 {
                        X::Num(i) if (0..fields.len() as i64).contains(&i) => i as usize,
                        _ => {
                            return Err(err(
                                b.0,
                                2049,
                                format!("د 0 نه تر {} پورې ثابته شمېره وليکه", fields.len() - 1),
                            ));
                        }
                    };
                    let ty = self.w.registry.resolve(p, &fields[index].ty)?;
                    let r = self.field(p, a, index, ty);
                    if take {
                        self.protect(r, p);
                    }
                    return Ok(r);
                }
                let b = self.expr(b, false)?;
                self.req(b, INT, p)?;
                let r = self.set(p, ELEMENT, Op::Index(a, b));
                self.w.types.element(a, r, p)?;
                if take {
                    self.protect(r, p)
                }
                r
            }
            X::Member(base, n, args) => self.member(p, base, n, args.as_ref(), take)?,
            X::Specialize(_, _, _) => return Err(err(p, 2045, "عمومي کار نشته")),
            X::Call(n, args) => {
                let h = self.held.len();
                let r = if self.is_closure(n) {
                    self.capture(p, args, expected, None)?
                } else if self.local_name(n) {
                    self.invoke(p, n, args)?
                } else {
                    self.call(p, n, args, None, expected)?
                };
                self.held.truncate(h);
                r
            }
        };
        Ok(r)
    }
    fn call(
        &mut self,
        p: usize,
        n: &str,
        args: &[(Option<String>, E)],
        receiver: Option<Id>,
        expected: Ty,
    ) -> Res<Id> {
        if let Some(ty) = self.w.registry.lookup(n) {
            return self.construct(p, ty, None, args);
        }
        let bad = || err(p, 2008, format!("د «{n}» قيمتونه سم نه دي")).hint("نومونه او شمېر وګوره");
        if let Some(&k) = self.w.names.get(n) {
            self.w.calls[self.fn_id].push(k);
            let f = self.w.sigs[k].f;
            if receiver.is_some()
                && !f.public
                && self.w.starts.partition_point(|b| *b <= p)
                    != self.w.starts.partition_point(|b| *b <= f.p)
            {
                return Err(err(p, 6018, "دا کار پټ دے")
                    .related(f.p)
                    .hint("ښکاره کار_وکړه"));
            }
            let mut ordered = vec![None; f.params.len()];
            if let Some(r) = receiver {
                let arg = *self.w.sigs[k].args.first().ok_or_else(bad)?;
                self.same(arg, r, p)?;
                ordered[0] = Some(r);
            }
            let skip = usize::from(receiver.is_some());
            let parameters = || {
                f.params
                    .iter()
                    .skip(skip)
                    .map(|a| a.name.as_str())
                    .collect::<Vec<_>>()
                    .join("، ")
            };
            let mut named_seen = false;
            for (i, (key, e)) in args.iter().enumerate() {
                let at = self.w.labels.get(&e.0).copied().unwrap_or(e.0);
                let j = if let Some(label) = key {
                    named_seen = true;
                    f.params
                        .iter()
                        .position(|a| a.name == *label)
                        .filter(|&j| j >= skip)
                        .ok_or_else(|| {
                            err(at, 2008, format!("د «{label}» په نوم قيمت نشته"))
                                .related(f.p)
                                .hint(if f.params.len() == skip {
                                    "دا کار بې له قيمتونو وکاروه".to_owned()
                                } else {
                                    format!("دا نومونه وکاروه — {}", parameters())
                                })
                        })?
                } else if named_seen {
                    return Err(err(e.0, 2008, "د نوم لرونکي قيمت نه پس نوم پکار دے")
                        .related(f.p)
                        .hint("بې نومه قيمتونه اول وليکه"));
                } else {
                    i + skip
                };
                let Some(param) = f.params.get(j) else {
                    return Err(err(
                        e.0,
                        2008,
                        format!(
                            "تر {} پورې قيمتونه پکار دي، {} ورکړے شوي دي",
                            f.params.len() - skip,
                            args.len()
                        ),
                    )
                    .related(f.p)
                    .hint("زيات قيمت لرې کړه"));
                };
                if ordered[j].is_some() {
                    return Err(err(at, 2008, format!("«{}» دوه ځله راغلے دے", param.name))
                        .related(param.p)
                        .hint("هر قيمت يو ځل وليکه"));
                }
                let arg = self.w.sigs[k].args[j];
                let a = self.expr_as(e, param.owns, self.w.types.domain[arg])?;
                self.same(arg, a, e.0).map_err(|mut d| {
                    if d.code == 2003 {
                        d.msg = format!("«{}» — {}", param.name, d.msg);
                        d.related = Some(param.p);
                    }
                    d
                })?;
                ordered[j] = Some(a)
            }
            if let Some((j, param)) = f
                .params
                .iter()
                .enumerate()
                .find(|(j, a)| ordered[*j].is_none() && a.default.is_none())
            {
                let ty = self
                    .w
                    .types
                    .show(self.w.types.domain[self.w.sigs[k].args[j]]);
                return Err(
                    err(p, 2008, format!("د «{}» قيمت پاتې دے — {ty}", param.name))
                        .related(param.p)
                        .hint(format!("د «{}» قيمت هم ورکړه", param.name)),
                );
            }
            let r = self.set(p, ANY, Op::Call(k, ordered));
            self.same(self.w.sigs[k].result, r, p)?;
            return Ok(r);
        }
        if let Some(index) = n
            .strip_prefix("__jaba_std_")
            .and_then(|v| v.parse::<usize>().ok())
        {
            return self.standard(p, index, args, expected);
        }
        if let Some(index) = n
            .strip_prefix("__jaba_ffi_")
            .and_then(|s| s.parse::<usize>().ok())
        {
            let f = self.w.foreign.get(index).ok_or_else(bad)?.clone();
            let fail = || {
                err(
                    p,
                    6301,
                    format!("د کار قيمتونه وګوره — {} ({})", f.alias, f.symbol),
                )
            };
            if args.len() != f.params.len() || args.iter().any(|a| a.0.is_some()) {
                return Err(fail());
            }
            let mut inputs = vec![];
            for ((_, e), ty) in args.iter().zip(&f.params) {
                let t = self.shape(p, *ty)?;
                let id = self.expr_as(e, false, t)?;
                self.req(id, t, e.0).map_err(|_| fail())?;
                inputs.push(id)
            }
            let result = self.shape(p, f.result)?;
            let ty = self.w.wrapper(p, result, Some(TEXT))?;
            return Ok(self.set(p, ty, Op::Foreign(Box::new(f), inputs)));
        }
        if let Some(result) = self.parallel(p, n, args) {
            return result;
        }
        if matches!(n, "نقل" | "انتقال") {
            let [(None, x)] = args else { return Err(bad()) };
            if n == "انتقال" {
                return self.expr_as(x, true, expected);
            }
            let value = self.expr_as(x, false, expected)?;
            self.req(value, VALUE & !TASK, p)?;
            let copy = self.set(p, VALUE, Op::Builtin("duplicate", vec![value]));
            self.same(value, copy, p)?;
            return Ok(copy);
        }
        if matches!(n, "قرض" | "حواله") {
            return Err(err(p, 3004, "حواله په خپل نوم کښې وساته").hint("view = قرض(x)"));
        }
        if matches!(n, "ترتيب_کړه" | "سرچپه_کړه" | "ورزيات_کړه") {
            return self.change_array(p, n, args);
        }
        if matches!(n, "لوے" | "وړوکے") {
            let [(None, x)] = args else { return Err(bad()) };
            let a = self.expr(x, false)?;
            self.req(a, SCALAR_ARRAY, p)?;
            let element = self.w.types.domain[a].element();
            if !element.is_concrete() {
                return Err(err(p, 2006, "د لړۍ قسم وليکه"));
            }
            let ty = self.w.wrapper(p, element, None)?;
            return Ok(self.set(
                p,
                ty,
                Op::Builtin(if n == "لوے" { "maximum" } else { "minimum" }, vec![a]),
            ));
        }
        let builtin: Option<(&str, Ty, &[Ty])> = match n {
            "بدل_کړه" => Some(("replace_text", TEXT, &[TEXT, TEXT, TEXT])),
            "صفا_کړه" => Some(("trim", TEXT, &[TEXT])),
            "جلا_کړه" => Some(("split", TEXT.array(), &[TEXT, TEXT])),
            "يوځاے_کړه" => Some(("join", TEXT, &[const { TEXT.array() }, TEXT])),
            "شمېره_ولوله" => {
                Some(("parse_int", self.w.wrapper(p, INT, Some(TEXT))?, &[TEXT]))
            }
            "اعشاري_کړه" => Some(("decimal", DECIMAL, &[INT])),
            "پوره_کړه" => Some(("integer", INT, &[DECIMAL, TEXT])),
            "ګرد_کړه" => Some(("round", DECIMAL, &[DECIMAL, INT, TEXT])),
            "اعشاري_تقسيم" => Some(("divide", DECIMAL, &[DECIMAL, DECIMAL, INT, TEXT])),
            _ => None,
        };
        if let Some((fun, ty, params)) = builtin {
            if args.len() != params.len() {
                return Err(bad());
            }
            let mut ids = Vec::new();
            for ((key, e), &t) in args.iter().zip(params) {
                if key.is_some() {
                    return Err(bad());
                }
                let r = self.expr(e, false)?;
                self.req(r, t, e.0)?;
                ids.push(r);
            }
            return Ok(self.set(p, ty, Op::Builtin(fun, ids)));
        }
        if n == "ولوله" {
            if !args.is_empty() {
                return Err(bad());
            }
            let maybe = self.w.wrapper(p, TEXT, None)?;
            let ty = self.w.wrapper(p, maybe, Some(TEXT))?;
            return Ok(self.set(p, ty, Op::Builtin("input", vec![])));
        }
        let (fun, ty, want) = match n {
            "فايل_ولوله" => ("read_file", self.w.wrapper(p, TEXT, Some(TEXT))?, TEXT),
            "د_ترتيب_شمېرې" => ("order", INT.array(), SCALAR_ARRAY),
            "کرښې" => ("lines", TEXT.array(), TEXT),
            "ولټوه" => ("find", self.w.wrapper(p, INT, None)?, SCALAR_ARRAY),
            "وليکه" => ("print", UNIT, SCALAR),
            "اوږدوالے" => ("len", INT, TEXT | ARRAY),
            "شمېر" => ("count", INT, SCALAR_ARRAY),
            "مجموعه" => ("sum", NUMBER, NUMBER.array()),
            _ => return Err(err(p, 1001, format!("«{n}» کار نشته"))),
        };
        if args.len()
            != if matches!(fun, "count" | "find") {
                2
            } else {
                1
            }
            || args.iter().any(|a| a.0.is_some())
        {
            return Err(bad());
        }
        let a = self.expr(&args[0].1, false)?;
        self.req(a, want, p)?;
        let mut ids = vec![a];
        if matches!(fun, "count" | "find") {
            let b = self.expr(&args[1].1, false)?;
            self.w.types.element(a, b, p)?;
            ids.push(b)
        }
        let r = self.set(p, ty, Op::Builtin(fun, ids));
        if fun == "sum" {
            self.w.types.element(a, r, p)?;
        }
        Ok(r)
    }
    fn finish(&mut self, body: &Block, function: bool) -> Res<()> {
        let ends = self.block(body, function)?;
        if !ends {
            let p = body.last().map_or(0, |s| s.0);
            self.req(self.result, UNIT, p)?;
            let u = self.lit(p, Lit::Unit);
            self.emit(p, Return(u))
        }
        Ok(())
    }
    fn block(&mut self, body: &Block, tail: bool) -> Res<bool> {
        let mut ends = false;
        for (idx, S(p, s)) in body.iter().enumerate() {
            let p = *p;
            let start = self.temps.len();
            let h = self.held.len();
            // Revisit the condition on each trip through a while loop.
            let pc = self.body.code.len() + usize::from(matches!(s, St::While(..)));
            self.body.statements.push((pc, p));
            match s {
                St::Expr(e) if !tail || idx + 1 != body.len() => {
                    match self.expr(e, false) {
                        Ok(id) => {
                            self.w.discarded.push((id, p));
                            if self.w.session.is_some()
                                && self.fn_id == self.w.sigs.len()
                                && self.scopes.len() == 1
                            {
                                self.set(p, UNIT, Op::Builtin("inspect", vec![id]));
                            }
                        }
                        Err(error) => {
                            // A discarded expression cannot introduce bindings. Never
                            // verify or emit partial IR after recovering here.
                            if self.w.errors.len() >= 20 {
                                return Err(error);
                            }
                            self.w.errors.push(error);
                        }
                    }
                }
                St::Expr(e) | St::Ret(Some(e)) => {
                    if self.fn_id == self.w.sigs.len() {
                        return Err(err(p, 2014, "واپس ورکړه د کار دننه وليکه"));
                    }
                    let v = self.expr_as(e, true, self.w.types.domain[self.result])?;
                    self.same(self.result, v, p)?;
                    self.emit(p, Return(v));
                    ends = true
                }
                St::Ret(None) => {
                    if self.fn_id == self.w.sigs.len() {
                        return Err(err(p, 2014, "واپس ورکړه د کار دننه وليکه"));
                    }
                    self.req(self.result, UNIT, p)?;
                    let v = self.lit(p, Lit::Unit);
                    self.emit(p, Return(v));
                    ends = true
                }
                St::Unpack(pattern, expr) => {
                    let source = self.expr(expr, true)?;
                    self.unpack(pattern, source)?;
                }
                St::Bind(n, k, t, E(at, X::Call(fun, args)))
                    if self.is_closure(fun)
                        && args.iter().skip(1).any(|(_, e)| self.is_reference(e)) =>
                {
                    if !k.is_empty() || self.local_name(n) {
                        return Err(callable::escape(*at));
                    }
                    let want = self.w.registry.annotation(p, t.as_deref(), VALUE)?;
                    let mut loans = vec![];
                    let value = self.capture(*at, args, want, Some(&mut loans))?;
                    self.req(value, want, p)?;
                    let id = self.reg(p, self.w.types.domain[value]);
                    self.bind(p, n, id, false, true)?;
                    self.assign(p, id, value)?;
                    self.w.functions.borrowed.insert(id, loans);
                }
                St::Bind(n, k, t, e) if self.is_reference(e) => {
                    self.reference(p, n, k, t.as_deref(), e)?;
                }
                St::Bind(n, k, t, e) => {
                    if k == "ټاکلے" {
                        let v = constant::eval(e, &|key| {
                            for scope in self.scopes.iter().rev() {
                                if scope.locals.contains_key(key) {
                                    return None;
                                }
                                if let Some(v) = scope.constants.get(key) {
                                    return Some(v.clone());
                                }
                            }
                            None
                        })?;
                        let r = self.expr(e, false)?;
                        self.req(r, v.ty(), p)?;
                        if let Some(t) = t {
                            self.req(r, self.w.registry.resolve(p, t)?, p)?
                        }
                        let sc = self.scopes.last_mut().unwrap();
                        if sc.locals.contains_key(n) || sc.constants.insert(n.clone(), v).is_some()
                        {
                            return Err(err(p, 1003, "تکراري نوم"));
                        }
                    } else {
                        let mut target = None;
                        let mut via = None;
                        if k.is_empty() && t.is_none() {
                            for scope in self.scopes.iter().rev() {
                                if scope.constants.contains_key(n) {
                                    return Err(err(p, 2009, "ثابت قيمت نه بدلېږي"));
                                }
                                if let Some(b) = scope.locals.get(n).cloned() {
                                    if let Some(ix) = &mut self.w.index {
                                        ix.locals.entry(b.id).or_default().push((p, n.to_owned()));
                                    }
                                    if !b.mutable {
                                        return Err(err(p, 2009, format!("«{n}» نه بدلېږي"))
                                            .related(self.w.types.at[b.id])
                                            .hint(format!("بدلېدونکی {n} = ...")));
                                    }
                                    let root = b.root.unwrap_or(b.id);
                                    if b.root.is_some() {
                                        via = Some(b.id)
                                    }
                                    if self.held.contains(&root) {
                                        return Err(err(p, 3003, "دا قيمت لا په قرض دے"));
                                    }
                                    let mut source = e;
                                    while let X::Call(fun, args) = &source.1 {
                                        if fun != "انتقال" || args.len() != 1 {
                                            break;
                                        }
                                        source = &args[0].1;
                                    }
                                    if matches!(&source.1,X::Name(name) if name==n) {
                                        self.protect(b.id, p)
                                    }
                                    target = Some(root);
                                    break;
                                }
                            }
                        }
                        let want = self.w.registry.annotation(
                            p,
                            t.as_deref(),
                            target.map_or(VALUE, |id| self.w.types.domain[id]),
                        )?;
                        let v = self.expr_as(e, true, want)?;
                        self.req(v, VALUE, p)?;
                        let r = if let Some(r) = target {
                            r
                        } else {
                            let r = self.reg(p, VALUE);
                            self.bind(p, n, r, k == "بدلېدونکی", false)?;
                            r
                        };
                        if let Some(t) = t {
                            self.req(r, self.w.registry.resolve(p, t)?, p)?
                        }
                        if let Some(alias) = via {
                            self.emit(p, Through(alias))
                        }
                        self.assign(p, r, v)?;
                    }
                }
                St::Lock(name, expr, body) => {
                    let lock = self.expr(expr, false)?;
                    self.req(lock, LOCK, p)?;
                    let guard = self.reg(p, GUARD);
                    self.emit(p, Set(guard, Op::Builtin("guard", vec![lock])));
                    self.scopes.push(Scope::default());
                    self.bind(p, name, guard, false, false)?;
                    ends |= self.block(body, false)?;
                    self.cleanup(self.scopes.len() - 1);
                    self.scopes.pop();
                }
                St::Match(value, arms) => ends |= self.matching(p, value, arms)?,
                St::If(test, yes, no) => {
                    let alt = self.label();
                    let done = self.label();
                    let c = self.expr(test, false)?;
                    self.req(c, BOOL, p)?;
                    self.emit(p, False(c, alt));
                    self.held.truncate(h);
                    let y = self.nested(yes)?;
                    self.emit(p, Jump(done));
                    self.emit(p, Label(alt));
                    let n = self.nested(no)?;
                    self.emit(p, Label(done));
                    ends |= y && n
                }
                St::Break | St::Continue => {
                    let &(d, step, end) = self
                        .loops
                        .last()
                        .ok_or_else(|| err(p, 2015, "دا يوازې په لوپ کښې چلېږي"))?;
                    self.cleanup(d);
                    self.emit(p, Jump(if matches!(s, St::Break) { end } else { step }));
                    ends = true
                }
                St::While(test, b) => {
                    let head = self.label();
                    let end = self.label();
                    self.emit(p, Label(head));
                    let c = self.expr(test, false)?;
                    self.req(c, BOOL, p)?;
                    self.emit(p, False(c, end));
                    self.held.truncate(h);
                    self.loops.push((self.scopes.len(), head, end));
                    self.nested(b)?;
                    self.loops.pop();
                    self.emit(p, Jump(head));
                    self.emit(p, Label(end));
                }
                St::Range(_, _, body) | St::For(_, _, body) => {
                    let head = self.label();
                    let step = self.label();
                    let end = self.label();
                    let (i, max, each) = if let St::Range(a, b, _) = s {
                        let i = self.expr(a, false)?;
                        let max = self.expr(b, false)?;
                        self.req(i, INT, p)?;
                        self.req(max, INT, p)?;
                        (i, max, None)
                    } else if let St::For(n, e, _) = s {
                        let arr = self.expr(e, false)?;
                        self.req(arr, ARRAY, p)?;
                        let len = self.set(p, INT, Op::Builtin("len", vec![arr]));
                        (self.lit(p, Lit::Int(0)), len, Some((n, arr)))
                    } else {
                        unreachable!()
                    };
                    self.emit(p, Label(head));
                    let c = self.set(
                        p,
                        BOOL,
                        Op::Binary(if each.is_some() { "<" } else { "<=" }, i, max),
                    );
                    self.emit(p, False(c, end));
                    self.loops.push((self.scopes.len(), step, end));
                    self.scopes.push(Scope::default());
                    if let Some((n, arr)) = each {
                        let r = self.reg(p, ELEMENT);
                        self.w.types.element(arr, r, p)?;
                        self.emit(p, Set(r, Op::Index(arr, i)));
                        self.bind(p, n, r, false, true)?
                    }
                    self.block(body, false)?;
                    self.cleanup(self.scopes.len() - 1);
                    self.scopes.pop();
                    self.loops.pop();
                    self.emit(p, Label(step));
                    let lt = self.set(p, BOOL, Op::Binary("<", i, max));
                    self.emit(p, False(lt, end));
                    let one = self.lit(p, Lit::Int(1));
                    let next = self.set(p, INT, Op::Binary("+", i, one));
                    self.assign(p, i, next)?;
                    self.emit(p, Jump(head));
                    self.emit(p, Label(end))
                }
            }
            self.flush(start);
            self.held.truncate(h);
        }
        Ok(ends)
    }
    fn nested(&mut self, b: &Block) -> Res<bool> {
        self.scopes.push(Scope::default());
        let ends = self.block(b, false)?;
        self.cleanup(self.scopes.len() - 1);
        self.scopes.pop();
        Ok(ends)
    }
}

impl Lower<'_, '_> {
    fn is_reference(&self, e: &E) -> bool {
        matches!(&e.1,X::Call(n,_) if matches!(n.as_str(),"قرض"|"حواله")
            && !self.w.names.contains_key(n)
            && !self.scopes.iter().any(|s|s.locals.contains_key(n)||s.constants.contains_key(n)))
    }
    fn reference(&mut self, p: usize, n: &str, k: &str, t: Option<&str>, e: &E) -> Res<()> {
        let invalid = || err(e.0, 3004, "حواله د يو موجود مالک نه واخله").hint("view = قرض(x)");
        let X::Call(fun, args) = &e.1 else {
            return Err(invalid());
        };
        let [(None, E(pos, X::Name(name)))] = args.as_slice() else {
            return Err(invalid());
        };
        let mut source = None;
        for s in self.scopes.iter().rev() {
            if s.constants.contains_key(name) {
                break;
            }
            if let Some(b) = s.locals.get(name) {
                source = Some(b.clone());
                break;
            }
        }
        let b = source.ok_or_else(invalid)?;
        if let Some(index) = &mut self.w.index {
            index
                .locals
                .entry(b.id)
                .or_default()
                .push((*pos, name.clone()));
        }
        if self.w.types.domain[b.id] == GUARD {
            return Err(
                err(*pos, 3104, "د تالا ساتونکے په قرض مه اخله").related(self.w.types.at[b.id])
            );
        }
        if self.w.functions.borrowed.contains_key(&b.id) {
            return Err(callable::escape(*pos).related(self.w.types.at[b.id]));
        }
        if b.root.is_some() || k == "ټاکلے" || n == name {
            return Err(invalid());
        }
        if k.is_empty()
            && t.is_none()
            && self
                .scopes
                .iter()
                .any(|s| s.locals.contains_key(n) || s.constants.contains_key(n))
        {
            return Err(err(p, 3004, "حوالې ته نوے نوم ورکړه"));
        }
        let exclusive = k == "بدلېدونکی";
        if exclusive && (fun != "حواله" || !b.mutable || b.borrowed || self.held.contains(&b.id))
        {
            return Err(err(*pos, 3005, "د ليکلو حواله بدلېدونکي مالک ته پکار ده")
                .related(self.w.types.at[b.id])
                .hint("بدلېدونکی edit = حواله(x)"));
        }
        let ty = self.w.registry.annotation(p, t, VALUE)?;
        let alias = self.reg(p, ty);
        self.same(b.id, alias, p)?;
        self.bind(p, n, alias, exclusive, true)?;
        self.scopes
            .last_mut()
            .unwrap()
            .locals
            .get_mut(n)
            .unwrap()
            .root = Some(b.id);
        self.emit(
            p,
            Loan {
                root: b.id,
                alias,
                exclusive,
            },
        );
        Ok(())
    }
}

// Add read-only probes after the ordinary ownership and outcome checks.
// An empty register after a move produces a tombstone, never an extra read.
impl Session {
    fn prepare(&mut self, ir: &mut jaba_ir::Program, main: usize) -> Res<()> {
        let Some(index) = ir.entry else { return Ok(()) };
        if index != main {
            return Err(err(0, 6401, "شروع په بېل فايل کښې وچلوه"));
        }
        let body = &mut ir.bodies[index];
        let Some(ret) = body.code.pop() else {
            return Err(err(0, 6401, "پيل نشته"));
        };
        let mut temp = |t| {
            let id = ir.types.len();
            ir.types.push(t);
            body.regs.push(id);
            id
        };
        let path = temp(TEXT);
        let done = temp(UNIT);
        body.code.push((
            0,
            Set(path, Op::Literal(Lit::Text(self.path.as_str().into()))),
        ));
        for (name, b) in &self.saved {
            let ty = ir.types[b.id];
            let array = ty & ARRAY != Ty::EMPTY;
            let element = if array { ty.element() } else { ty };
            let bad = || {
                err(
                    0,
                    6402,
                    format!("«{name}» دلته يوازې ساده قيمت يا لړۍ ساتلے شې"),
                )
            };
            if b.root.is_some() {
                return Err(bad());
            }
            let kind = match element {
                INT => "int",
                BOOL => "bool",
                CHAR => "char",
                DECIMAL => "decimal",
                TEXT => "text",
                _ => return Err(bad()),
            };
            self.locals.push((
                name.clone(),
                b.mutable,
                if array {
                    format!("[{kind}]")
                } else {
                    kind.into()
                },
            ));
            body.code
                .push((0, Set(done, Op::Builtin("snapshot", vec![path, b.id]))));
        }
        body.code.push(ret);
        Ok(())
    }
}
