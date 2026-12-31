//! Typed register IR. Labels and branches delimit basic blocks. Value IDs
//! are global to a compilation, while storage belongs to a call frame.
use jaba_source::{Res, err};
use std::collections::HashSet;
pub type Id = usize;
mod types;
pub use types::*;
#[derive(Debug, Clone, PartialEq)]
pub enum Lit {
    Int(i64),
    Decimal(i64),
    Bool(bool),
    Char(char),
    Text(std::sync::Arc<str>),
    Unit,
}
impl Lit {
    pub fn ty(&self) -> Ty {
        match self {
            Self::Int(_) => INT,
            Self::Decimal(_) => DECIMAL,
            Self::Bool(_) => BOOL,
            Self::Text(_) => TEXT,
            Self::Char(_) => CHAR,
            Self::Unit => UNIT,
        }
    }
}
#[derive(Debug, Clone)]
pub enum Op {
    Literal(Lit),
    Read(Id, bool),
    Unary(&'static str, Id),
    Binary(&'static str, Id, Id),
    Array(Vec<Id>),
    Record(usize, Vec<Id>),
    Index(Id, Id),
    Format(Vec<Id>),
    Builtin(&'static str, Vec<Id>),
    Call(usize, Vec<Option<Id>>),
    Spawn(usize, Vec<Option<Id>>),
    /// Synchronous catalog callback and optional environment with prefix arity.
    Apply(usize, Vec<Id>, Option<(Id, usize)>),
    Foreign(Box<jaba_catalog::Foreign>, Vec<Id>),
}
#[derive(Debug)]
pub enum Inst {
    Set(Id, Op),
    // References carry no machine pointer. Through marks the following
    // load or store as an access via this local reference.
    Loan {
        root: Id,
        alias: Id,
        exclusive: bool,
    },
    Through(Id),
    Drop(Id),
    Label(usize),
    Jump(usize),
    False(Id, usize),
    Supplied(usize, usize),
    Return(Id),
    /// No target matched a closed set of checked function values.
    Trap,
}
#[derive(Debug, Default)]
pub struct Body {
    pub params: Vec<Id>,
    pub regs: Vec<Id>,
    pub code: Vec<(usize, Inst)>,
    /// Statement boundaries (instruction index, original byte offset).
    pub statements: Vec<(usize, usize)>,
    pub locals: Vec<(Id, String)>,
}
#[derive(Debug)]
pub struct Export {
    pub name: String,
    pub index: usize,
    pub result: Ty,
    pub wrapped: u8,
}
#[derive(Debug)]
pub struct Program {
    pub exports: Vec<Export>,
    pub types: Vec<Ty>,
    pub bodies: Vec<Body>,
    pub entry: Option<usize>,
}
impl Program {
    pub fn verify(&self) -> Res<()> {
        if self.entry.is_some_and(|i| i >= self.bodies.len()) {
            return Err(err(0, 9001, "ناسم پيل"));
        }
        for b in &self.bodies {
            let regs: HashSet<_> = b.regs.iter().copied().collect();
            let labels: HashSet<_> = b
                .code
                .iter()
                .filter_map(|(_, i)| {
                    if let Inst::Label(l) = i {
                        Some(l)
                    } else {
                        None
                    }
                })
                .collect();
            if regs
                .iter()
                .any(|i| !self.types.get(*i).is_some_and(|t| t.is_concrete()))
                || !b.params.iter().all(|i| regs.contains(i))
            {
                return Err(err(0, 9002, "ناسم قسم"));
            }
            for (p, i) in &b.code {
                let ok = match i {
                    Inst::Label(_) | Inst::Trap => true,
                    Inst::Jump(l) => labels.contains(l),
                    Inst::False(a, l) => {
                        regs.contains(a) && self.types[*a] == BOOL && labels.contains(l)
                    }
                    Inst::Supplied(a, l) => *a < b.params.len() && labels.contains(l),
                    Inst::Loan { root, alias, .. } => {
                        regs.contains(root)
                            && regs.contains(alias)
                            && root != alias
                            && self.types[*root] == self.types[*alias]
                    }
                    Inst::Through(a) | Inst::Drop(a) | Inst::Return(a) => regs.contains(a),
                    Inst::Set(a, op) => {
                        regs.contains(a)
                            && match op {
                                Op::Literal(x) => self.types[*a] == x.ty(),
                                Op::Read(r, _) => {
                                    regs.contains(r) && self.types[*a] == self.types[*r]
                                }
                                Op::Unary(_, r) => regs.contains(r),
                                Op::Index(x, y) => {
                                    regs.contains(x)
                                        && regs.contains(y)
                                        && self.types[*y] == INT
                                        && self.types[*x].element() == self.types[*a]
                                }
                                Op::Binary(_, x, y) => regs.contains(x) && regs.contains(y),
                                Op::Call(k, v) | Op::Spawn(k, v) => {
                                    self.bodies.get(*k).is_some_and(|f| {
                                        v.len() == f.params.len()
                                            && v.iter().flatten().all(|r| regs.contains(r))
                                    })
                                }
                                Op::Apply(k, v, env) => {
                                    let bound = env.map_or(0, |(_, n)| n);
                                    env.is_none_or(|(id, n)| {
                                        n > 0
                                            && regs.contains(&id)
                                            && self.types[id] & NOMINAL != Ty::EMPTY
                                    }) && self.bodies.get(*k).is_some_and(|body| {
                                        body.params.get(bound..).is_some_and(|args| {
                                            matches!(args.len(), 1 | 2)
                                                && args
                                                    .iter()
                                                    .all(|id| self.types.get(*id) == Some(&INT))
                                        })
                                    }) && v.len() == 3
                                        && v.iter().all(|id| regs.contains(id))
                                }
                                Op::Foreign(f, args) => {
                                    args.len() == f.params.len()
                                        && args.iter().all(|id| regs.contains(id))
                                        && f.result.native_tag().is_some()
                                }
                                Op::Record(_, v) => {
                                    self.types[*a] & NOMINAL != Ty::EMPTY
                                        && v.iter().all(|r| regs.contains(r))
                                }
                                Op::Array(v) => {
                                    let elem = self.types[*a].element();
                                    elem != Ty::EMPTY
                                        && v.iter()
                                            .all(|id| regs.contains(id) && self.types[*id] == elem)
                                }
                                Op::Builtin(_, v) | Op::Format(v) => {
                                    v.iter().all(|r| regs.contains(r))
                                }
                            }
                    }
                };
                if !ok {
                    return Err(err(*p, 9003, "ناسم منځنی کوډ"));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_array_element_and_index_types() {
        let t = Ty::nominal(0).unwrap();
        let mut program = Program {
            exports: vec![],
            types: vec![t, t.array(), INT, t],
            bodies: vec![Body {
                regs: vec![0, 1, 2, 3],
                code: vec![
                    (10, Inst::Set(1, Op::Array(vec![0]))),
                    (20, Inst::Set(3, Op::Index(1, 2))),
                ],
                ..Body::default()
            }],
            entry: Some(0),
        };
        program.verify().unwrap();
        for (id, bad, at) in [
            (0, Ty::nominal(1).unwrap(), 10),
            (1, t, 10),
            (2, BOOL, 20),
            (3, INT, 20),
        ] {
            let old = std::mem::replace(&mut program.types[id], bad);
            let error = program.verify().unwrap_err();
            assert_eq!((error.code, error.p), (9003, at));
            program.types[id] = old;
        }
    }
}
