//! Monomorphic constraints. A bitset is the remaining domain of a variable.
//! The work list also propagates element constraints in both directions.
use jaba_ir::*;
use jaba_source::{Res, err};
use std::collections::{BTreeMap, VecDeque};
#[derive(Default)]
pub struct Types {
    pub names: BTreeMap<Ty, String>,
    pub tuples: BTreeMap<Ty, Vec<Ty>>,
    pub arguments: BTreeMap<Ty, Vec<Ty>>,
    pub domain: Vec<Ty>,
    pub at: Vec<usize>,
    edges: Vec<Vec<(Id, i8)>>,
}
pub fn named(t: &str) -> Ty {
    match t {
        "lock" => LOCK,
        "channel" => CHANNEL,
        "dictionary" => DICT,
        "int" => INT,
        "decimal" => DECIMAL,
        "char" => CHAR,
        "text" => TEXT,
        "bool" => BOOL,
        "unit" => UNIT,
        s if s.starts_with('[') => named(&s[1..s.len() - 1]).array(),
        _ => Ty::EMPTY,
    }
}
pub(super) fn invalid_element(p: usize) -> jaba_source::Error {
    err(
        p,
        4001,
        format!(
            "د لړۍ دننه ساده قيمت، جوړښت، انتخاب يا بله لړۍ وليکه. د لړيو حد {MAX_ARRAY_DEPTH} دے"
        ),
    )
}
impl Types {
    pub(super) fn describe_outcome(&mut self, t: Ty, ok: Ty, reason: Option<Ty>) {
        let name = if reason.is_some() {
            "نتيجه"
        } else {
            "امکان"
        };
        self.names.insert(t, name.into());
        self.arguments
            .insert(t, std::iter::once(ok).chain(reason).collect());
    }
    pub(super) fn show(&self, t: Ty) -> String {
        if let Some(fields) = self.tuples.get(&t) {
            let items = fields.iter().map(|ty| self.show(*ty)).collect::<Vec<_>>();
            return format!("({})", items.join("، "));
        }
        if let Some(name) = self.names.get(&t) {
            if let Some(args) = self.arguments.get(&t) {
                let args = args.iter().map(|ty| self.show(*ty)).collect::<Vec<_>>();
                if name == jaba_syntax::CALLABLE
                    && let Some((result, params)) = args.split_last()
                {
                    return format!("کار({}) -> {result}", params.join("، "));
                }
                return format!("{name}[{}]", args.join("، "));
            }
            return name.clone();
        }
        if t.is_concrete() && t.element() != Ty::EMPTY {
            return format!("لړۍ[{}]", self.show(t.element()));
        }
        match t {
            LOCK => "تالا",
            CHANNEL => "چينل",
            INT => "پوره شمېره",
            DECIMAL => "اعشاري شمېره",
            NUMBER => "شمېره",
            BOOL => "هو_نه",
            CHAR => "حرف",
            TEXT => "ليک",
            UNIT => "تش",
            SCALAR => "ساده قيمت",
            SCALAR_ARRAY => "د ساده قيمتونو لړۍ",
            DICT => "قاموس",
            x if x & ARRAY != Ty::EMPTY => "لړۍ",
            _ => "قيمت",
        }
        .into()
    }
    pub fn new_var(&mut self, p: usize, t: Ty) -> Id {
        let i = self.domain.len();
        self.at.push(p);
        self.domain.push(t);
        self.edges.push(vec![]);
        i
    }
    pub fn same(&mut self, a: Id, b: Id, p: usize) -> Res<()> {
        self.link(a, b, 0, p)
    }
    pub fn element(&mut self, a: Id, elem: Id, p: usize) -> Res<()> {
        self.require(a, ARRAY, p)?;
        if self.domain[elem] & ELEMENT == Ty::EMPTY {
            return Err(invalid_element(p));
        }
        self.require(elem, ELEMENT, p)?;
        self.link(a, elem, -1, p)
    }
    fn link(&mut self, a: Id, b: Id, k: i8, p: usize) -> Res<()> {
        self.edges[a].push((b, k));
        self.edges[b].push((a, -k));
        self.propagate(VecDeque::from([a, b]), p)
    }
    pub fn require(&mut self, a: Id, t: Ty, p: usize) -> Res<()> {
        if self.domain[a] & t == Ty::EMPTY {
            return Err(self.mismatch(a, t, p));
        }
        if self.domain[a] & t != self.domain[a] {
            self.domain[a] &= t;
            self.propagate(VecDeque::from([a]), p)?
        }
        Ok(())
    }
    fn mismatch(&self, a: Id, t: Ty, p: usize) -> jaba_source::Error {
        let mut e = err(
            p,
            2003,
            format!(
                "قسم سم نه دے. {} پکار دے، {} ورکړے شوے دے",
                self.show(t),
                self.show(self.domain[a])
            ),
        )
        .hint(match (t, self.domain[a]) {
            (INT, TEXT) => "شمېره بې له نښو وليکه يا د «شمېره_ولوله» نتيجه په «وګوره» کښې وګوره",
            (TEXT, INT) => "د ليک دپاره شمېره په نښو کښې وليکه، لکه \"۲\"",
            _ => "دواړه قيمتونه د يو قسم کړه",
        });
        if self.at[a] != p {
            e.related = Some(self.at[a]);
        }
        e
    }
    fn propagate(&mut self, mut q: VecDeque<Id>, p: usize) -> Res<()> {
        while let Some(i) = q.pop_front() {
            for &(j, k) in &self.edges[i] {
                let allowed = if k < 0 {
                    self.domain[i].element()
                } else if k > 0 {
                    self.domain[i].array()
                } else {
                    self.domain[i]
                };
                let old = self.domain[j];
                let new = old & allowed;
                if new == Ty::EMPTY {
                    return Err(self.mismatch(j, allowed, p));
                }
                if new != old {
                    self.domain[j] = new;
                    q.push_back(j)
                }
            }
        }
        Ok(())
    }
}
