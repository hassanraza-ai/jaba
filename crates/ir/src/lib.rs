//! Typed register IR. Labels and branches delimit basic blocks. Value IDs
//! are global to a compilation, while storage belongs to a call frame.
use jaba_source::{Res, err};
use std::collections::HashSet;
pub type Id = usize;
mod types;
mod verify;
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
    /// An exhaustive dispatch had no matching target.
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
        let frames = self
            .bodies
            .iter()
            .map(|b| verify::Frame::new(b, &self.types))
            .collect::<Res<Vec<_>>>()?;
        // Reuse one table across bodies. Global register ids may be sparse
        // within a body, but the initializer only needs a bit per local slot.
        let mut slots = vec![usize::MAX; self.types.len()];
        for (b, frame) in self.bodies.iter().zip(frames.iter()) {
            let labels = &frame.labels;
            for (local, &id) in b.regs.iter().enumerate() {
                if !self.types.get(id).is_some_and(|t| t.is_concrete()) {
                    return Err(err(0, 9002, "ناسم قسم"));
                }
                if slots[id] != usize::MAX {
                    return Err(err(0, 9003, "ناسم منځنی کوډ"));
                }
                slots[id] = local;
            }
            let member = |id: &Id| slots.get(*id).is_some_and(|&i| i != usize::MAX);
            if !b.params.iter().all(member) || b.locals.iter().any(|(r, _)| !member(r)) {
                return Err(err(0, 9002, "ناسم قسم"));
            }
            for (p, i) in &b.code {
                let ok = match i {
                    Inst::Label(_) | Inst::Trap => true,
                    Inst::Jump(l) => labels.contains_key(l),
                    Inst::False(a, l) => {
                        member(a) && self.types[*a] == BOOL && labels.contains_key(l)
                    }
                    Inst::Supplied(a, l) => *a < b.params.len() && labels.contains_key(l),
                    Inst::Loan { root, alias, .. } => {
                        member(root)
                            && member(alias)
                            && root != alias
                            && self.types[*root] == self.types[*alias]
                    }
                    Inst::Through(a) | Inst::Drop(a) | Inst::Return(a) => member(a),
                    Inst::Set(a, op) => {
                        member(a)
                            && match op {
                                Op::Literal(x) => self.types[*a] == x.ty(),
                                Op::Read(r, _) => member(r) && self.types[*a] == self.types[*r],
                                Op::Unary(_, r) => member(r),
                                Op::Index(x, y) => {
                                    member(x)
                                        && member(y)
                                        && self.types[*y] == INT
                                        && self.types[*x].element() == self.types[*a]
                                }
                                Op::Binary(_, x, y) => member(x) && member(y),
                                Op::Call(k, v) | Op::Spawn(k, v) => {
                                    self.bodies.get(*k).is_some_and(|f| {
                                        let spawn = matches!(op, Op::Spawn(..));
                                        (!spawn || self.types[*a] == TASK)
                                            && v.iter().flatten().all(member)
                                            && frames[*k].accepts(
                                                f,
                                                v,
                                                &self.types,
                                                if spawn { INT } else { self.types[*a] },
                                            )
                                    })
                                }
                                Op::Apply(k, v, env) => {
                                    let bound = env.map_or(0, |(_, n)| n);
                                    env.is_none_or(|(id, n)| {
                                        n > 0
                                            && member(&id)
                                            && self.types[id] & NOMINAL != Ty::EMPTY
                                    }) && self.bodies.get(*k).is_some_and(|body| {
                                        body.params.get(bound..).is_some_and(|args| {
                                            matches!(args.len(), 1 | 2)
                                                && args
                                                    .iter()
                                                    .all(|id| self.types.get(*id) == Some(&INT))
                                        })
                                    }) && v.len() == 3
                                        && v.iter().all(member)
                                }
                                Op::Foreign(f, args) => {
                                    args.len() == f.params.len()
                                        && args.iter().all(member)
                                        && f.result.native_tag().is_some()
                                }
                                Op::Record(_, v) => {
                                    self.types[*a] & NOMINAL != Ty::EMPTY && v.iter().all(member)
                                }
                                Op::Array(v) => {
                                    let elem = self.types[*a].element();
                                    elem != Ty::EMPTY
                                        && v.iter().all(|id| member(id) && self.types[*id] == elem)
                                }
                                Op::Builtin(_, v) | Op::Format(v) => v.iter().all(member),
                            }
                    }
                };
                if !ok {
                    return Err(err(*p, 9003, "ناسم منځنی کوډ"));
                }
            }
            frame.check(b, &self.types, &slots)?;
            for &id in &b.regs {
                slots[id] = usize::MAX;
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
                params: vec![0, 2],
                code: vec![
                    (10, Inst::Set(1, Op::Array(vec![0]))),
                    (20, Inst::Set(3, Op::Index(1, 2))),
                    (30, Inst::Return(3)),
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
