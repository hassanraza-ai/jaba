//! Typed register IR. Labels and branches delimit basic blocks. Value IDs
//! are global to a compilation, while storage belongs to a call frame.
use jaba_source::{Res, err};
use std::collections::HashSet;
pub type Id = usize;
pub type Ty = u128;
pub const INT: Ty = 1;
pub const BOOL: Ty = 2;
pub const CHAR: Ty = 4;
pub const TEXT: Ty = 8;
pub const DECIMAL: Ty = 16;
pub const NUMBER: Ty = INT | DECIMAL;
pub const SCALAR: Ty = 31;
pub const ELEMENT_SHIFT: i8 = 5;
pub const ARRAY: Ty = SCALAR << ELEMENT_SHIFT;
// Keep the low bits for scalar and array constraints. Remaining bits
// identify nominal types within one compilation, never in the ABI.
pub const NOMINAL: Ty = Ty::MAX << 16;
pub const DICT: Ty = 1 << 11;
pub const CHANNEL: Ty = 1 << 13;
pub const LOCK: Ty = 1 << 14;
pub const GUARD: Ty = 1 << 15;
pub const TASK: Ty = 1 << 12;
pub const VALUE: Ty = SCALAR | ARRAY | NOMINAL | DICT | TASK | CHANNEL | LOCK;
pub const UNIT: Ty = 1024;
pub const ANY: Ty = VALUE | UNIT;
pub const OWNED: Ty = TEXT | ARRAY | NOMINAL | DICT | TASK | CHANNEL | LOCK | GUARD;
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
    Apply(usize, Vec<Id>),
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
                .any(|i| !self.types.get(*i).is_some_and(|t| t.is_power_of_two()))
                || !b.params.iter().all(|i| regs.contains(i))
            {
                return Err(err(0, 9002, "ناسم قسم"));
            }
            for (p, i) in &b.code {
                let ok = match i {
                    Inst::Label(_) => true,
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
                                Op::Binary(_, x, y) | Op::Index(x, y) => {
                                    regs.contains(x) && regs.contains(y)
                                }
                                Op::Call(k, v) | Op::Spawn(k, v) => {
                                    self.bodies.get(*k).is_some_and(|f| {
                                        v.len() == f.params.len()
                                            && v.iter().flatten().all(|r| regs.contains(r))
                                    })
                                }
                                Op::Apply(k, v) => {
                                    self.bodies.get(*k).is_some_and(|body| {
                                        matches!(body.params.len(), 1 | 2)
                                            && body
                                                .params
                                                .iter()
                                                .all(|id| self.types.get(*id) == Some(&INT))
                                    }) && v.len() == 3
                                        && v.iter().all(|id| regs.contains(id))
                                }
                                Op::Foreign(f, args) => {
                                    args.len() == f.params.len()
                                        && args.iter().all(|id| regs.contains(id))
                                        && f.result.native_tag().is_some()
                                }
                                Op::Record(_, v) => {
                                    self.types[*a] & NOMINAL != 0
                                        && v.iter().all(|r| regs.contains(r))
                                }
                                Op::Builtin(_, v) | Op::Array(v) | Op::Format(v) => {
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
