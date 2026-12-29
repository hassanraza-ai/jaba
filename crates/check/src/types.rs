//! Monomorphic constraints. A bitset is the remaining domain of a variable.
//! The work list also propagates element constraints in both directions.
use jaba_ir::*;
use jaba_source::{Res, err};
use std::collections::VecDeque;
#[derive(Default)]
pub struct Types {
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
        s if s.starts_with('[') => (named(&s[1..s.len() - 1]) & SCALAR) << ELEMENT_SHIFT,
        _ => 0,
    }
}
fn show(t: Ty) -> &'static str {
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
        SCALAR => "يو قيمت",
        x if x & ARRAY != 0 => "لړۍ",
        _ => "قيمت",
    }
}
impl Types {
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
        self.require(elem, SCALAR, p)?;
        self.link(a, elem, -ELEMENT_SHIFT, p)
    }
    fn link(&mut self, a: Id, b: Id, k: i8, p: usize) -> Res<()> {
        self.edges[a].push((b, k));
        self.edges[b].push((a, -k));
        self.propagate(VecDeque::from([a, b]), p)
    }
    pub fn require(&mut self, a: Id, t: Ty, p: usize) -> Res<()> {
        if self.domain[a] & t == 0 {
            return Err(self.mismatch(a, t, p));
        }
        if self.domain[a] & t != self.domain[a] {
            self.domain[a] &= t;
            self.propagate(VecDeque::from([a]), p)?
        }
        Ok(())
    }
    fn mismatch(&self, a: Id, t: Ty, p: usize) -> jaba_source::Error {
        err(
            p,
            2003,
            format!(
                "قسم سم نه دے. {} پکار دے، {} ورکړے شوے دے",
                show(t),
                show(self.domain[a])
            ),
        )
        .related(self.at[a])
        .hint(
            if matches!((t, self.domain[a]), (INT, TEXT) | (TEXT, INT)) {
                "شمېره بې له نښو وليکه. د ليک نه شمېره جوړول به په بله نسخه کښې راشي"
            } else {
                "د دواړو قيمتونو قسمونه وګوره"
            },
        )
    }
    fn propagate(&mut self, mut q: VecDeque<Id>, p: usize) -> Res<()> {
        while let Some(i) = q.pop_front() {
            for &(j, k) in &self.edges[i] {
                let allowed = if k < 0 {
                    self.domain[i] >> ELEMENT_SHIFT
                } else if k > 0 {
                    self.domain[i] << ELEMENT_SHIFT
                } else {
                    self.domain[i]
                };
                let old = self.domain[j];
                let new = old & allowed;
                if new == 0 {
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
