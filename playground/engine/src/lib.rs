//! Single-use, import-free WebAssembly worker. The frontend and checked IR
//! are identical to the native compiler. Only pure classroom operations run.
use jaba_ir::*;
use std::{collections::HashMap, rc::Rc};
use unicode_segmentation::UnicodeSegmentation;
type Result<T> = std::result::Result<T, u32>;
const LIMIT: u32 = 6501;
const UNSUPPORTED: u32 = 6502;
const BUG: u32 = 9001;
const MAX: usize = 65536;

#[derive(Clone, PartialEq)]
enum Value {
    Scalar(Lit),
    Array(Rc<Vec<Value>>),
    Record(usize, Rc<Vec<Value>>),
}
use Value::*;
fn int(n: i64) -> Value {
    Scalar(Lit::Int(n))
}
fn boolean(v: bool) -> Value {
    Scalar(Lit::Bool(v))
}
fn number(x: &Value) -> Result<i64> {
    match x {
        Scalar(Lit::Int(n) | Lit::Decimal(n)) => Ok(*n),
        Scalar(Lit::Char(c)) => Ok(*c as i64),
        _ => Err(BUG),
    }
}
fn display(x: &Value) -> Result<String> {
    Ok(match x {
        Scalar(Lit::Int(n)) => n.to_string(),
        Scalar(Lit::Decimal(n)) => jaba_decimal::display(*n),
        Scalar(Lit::Bool(b)) => if *b { "سم" } else { "ناسم" }.into(),
        Scalar(Lit::Char(c)) => c.to_string(),
        Scalar(Lit::Text(t)) => t.to_string(),
        _ => return Err(UNSUPPORTED),
    })
}
fn at(xs: &[Value], index: &Value) -> Result<Value> {
    xs.get(number(index)? as usize).cloned().ok_or(5004)
}
fn binary(op: &str, x: &Value, y: &Value) -> Result<Value> {
    match op {
        "==" => return Ok(boolean(x == y)),
        "!=" => return Ok(boolean(x != y)),
        _ => {}
    }
    let (a, b) = (number(x)?, number(y)?);
    match op {
        "<" => return Ok(boolean(a < b)),
        ">" => return Ok(boolean(a > b)),
        "<=" => return Ok(boolean(a <= b)),
        ">=" => return Ok(boolean(a >= b)),
        _ => {}
    }
    if matches!(x, Scalar(Lit::Decimal(_))) {
        let sign = if op == "**" { b'^' } else { op.as_bytes()[0] };
        return jaba_decimal::calculate(sign, a, b)
            .map(|n| Scalar(Lit::Decimal(n)))
            .map_err(|f| 5000 + f as u32);
    }
    match op {
        "+" => a.checked_add(b),
        "-" => a.checked_sub(b),
        "*" => a.checked_mul(b),
        "/" | "%" if b == 0 => return Err(5002),
        "/" => a.checked_div(b),
        "%" => a.checked_rem(b),
        "**" if b < 0 => return Err(5003),
        "**" if a.abs_diff(0) <= 1 && b > 0 => Some(if b % 2 == 1 { a } else { a * a }),
        "**" => u32::try_from(b).ok().and_then(|b| a.checked_pow(b)),
        _ => return Err(UNSUPPORTED),
    }
    .map(int)
    .ok_or(5001)
}

struct Machine<'a> {
    pr: &'a Program,
    output: String,
    available: usize,
    pos: usize,
}
type Slots = HashMap<Id, Value>;
impl Machine<'_> {
    fn charge(&mut self, n: usize) -> Result<()> {
        self.available = self.available.checked_sub(n).ok_or(LIMIT)?;
        Ok(())
    }
    fn call(&mut self, idx: usize, args: Vec<Option<Value>>, depth: usize) -> Result<Value> {
        if depth >= 96 {
            return Err(LIMIT);
        }
        let body = &self.pr.bodies[idx];
        self.charge(body.code.len())?;
        let mut slots = Slots::new();
        for (&id, v) in body.params.iter().zip(&args) {
            if let Some(x) = v {
                slots.insert(id, x.clone());
            }
        }
        let labels: HashMap<_, _> = body
            .code
            .iter()
            .enumerate()
            .filter_map(|(i, (_, s))| {
                if let Inst::Label(k) = s {
                    Some((*k, i))
                } else {
                    None
                }
            })
            .collect();
        let mut pc = 0;
        while let Some((p, s)) = body.code.get(pc) {
            self.pos = *p;
            self.charge(1)?;
            pc += 1;
            match s {
                Inst::Set(id, op) => {
                    let value = self.eval(op, &slots, self.pr.types[*id], depth)?;
                    slots.insert(*id, value);
                }
                Inst::Drop(id) => {
                    slots.remove(id);
                }
                Inst::Jump(k) => pc = labels[k],
                Inst::False(id, k) if slots[id] == boolean(false) => pc = labels[k],
                Inst::Supplied(i, k) if args[*i].is_some() => pc = labels[k],
                Inst::Return(id) => return slots.remove(id).ok_or(BUG),
                _ => {}
            }
        }
        Err(BUG)
    }
    fn eval(&mut self, op: &Op, s: &Slots, ty: Ty, depth: usize) -> Result<Value> {
        let list = |ids: &[Id]| Rc::new(ids.iter().map(|i| s[i].clone()).collect());
        Ok(match op {
            Op::Read(i, _) => s[i].clone(),
            Op::Literal(x) => Scalar(x.clone()),
            Op::Unary("!", i) => boolean(s[i] == boolean(false)),
            Op::Unary(_, i) => binary(
                "-",
                &if ty == DECIMAL {
                    Scalar(Lit::Decimal(0))
                } else {
                    int(0)
                },
                &s[i],
            )?,
            Op::Binary(o, a, b) => binary(o, &s[a], &s[b])?,
            Op::Call(k, v) => self.call(
                *k,
                v.iter().map(|i| i.map(|id| s[&id].clone())).collect(),
                depth + 1,
            )?,
            Op::Array(ids) => Array(list(ids)),
            Op::Record(tag, ids) => Record(*tag, list(ids)),
            Op::Index(i, j) => match &s[i] {
                Array(xs) => at(xs, &s[j])?,
                _ => return Err(UNSUPPORTED),
            },
            Op::Format(ids) => {
                let mut text = String::new();
                for i in ids {
                    text.push_str(&display(&s[i])?);
                    if text.len() > MAX {
                        return Err(LIMIT);
                    }
                }
                self.charge(text.len())?;
                Scalar(Lit::Text(text.into()))
            }
            Op::Builtin(name, ids) => {
                let values: Vec<_> = ids.iter().map(|id| &s[id]).collect();
                match (*name, values.as_slice()) {
                    ("print", [x]) => {
                        self.output.push_str(&display(x)?);
                        self.output.push('\n');
                        if self.output.len() > MAX {
                            return Err(LIMIT);
                        }
                        Scalar(Lit::Unit)
                    }
                    ("len", [Array(xs)]) => int(xs.len() as i64),
                    ("len", [Scalar(Lit::Text(t))]) => int(t.graphemes(true).count() as i64),
                    ("count", [Array(xs), x]) => int(xs.iter().filter(|v| v == x).count() as i64),
                    ("sum", [Array(xs)]) => {
                        let n = xs
                            .iter()
                            .try_fold(0i64, |n, x| n.checked_add(number(x)?).ok_or(5001u32))?;
                        if ty == DECIMAL {
                            Scalar(Lit::Decimal(n))
                        } else {
                            int(n)
                        }
                    }
                    ("tag", [Record(tag, _)]) => int(*tag as i64),
                    ("field", [Record(_, xs), i]) => at(xs, i)?,
                    ("duplicate", [x]) => (*x).clone(),
                    _ => return Err(UNSUPPORTED),
                }
            }
            _ => return Err(UNSUPPORTED),
        })
    }
}
fn evaluate(src: &str) -> String {
    let checked = jaba_source::scan(src)
        .and_then(|(tokens, _)| jaba_syntax::parse(tokens))
        .and_then(|ast| jaba_check::check_all(&ast));
    let pr = match checked {
        Ok(pr) => pr,
        Err(ds) => {
            return ds
                .into_iter()
                .take(5)
                .map(|e| e.render("lesson.jaba", src, "normal"))
                .collect::<Vec<_>>()
                .join("\n");
        }
    };
    let Some(entry) = pr.entry else {
        return "J2012 شروع يا يوه چلېدونکې کرښه وليکه".into();
    };
    let mut vm = Machine {
        pr: &pr,
        output: String::new(),
        available: 200_000,
        pos: 0,
    };
    if let Err(code) = vm.call(entry, vec![], 0) {
        let (line, col) = jaba_source::loc(src, vm.pos);
        let message = match code {
            5001 => "شمېره د حد نه زياته ده",
            5002 => "په صفر تقسيم نه کېږي",
            5003 => "منفي طاقت نه شي کارېدے",
            5004 => "دا ځاے په لړۍ کښې نشته",
            LIMIT => "د تمرين حد ختم شو",
            UNSUPPORTED => "دا کار په خپل کمپيوټر وچلوه",
            _ => "غلطي",
        };
        return format!("{}lesson.jaba:{line}:{col} J{code} — {message}", vm.output);
    }
    vm.output
}

static mut INPUT: [u8; MAX] = [0; MAX];
#[unsafe(no_mangle)]
pub extern "C" fn input() -> *mut u8 {
    (&raw mut INPUT).cast()
}
/// # Safety
/// One invocation per worker, after the host copies len UTF-8 bytes into
/// input(). The output lives until the worker and its whole memory are dropped.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run(len: usize) -> u64 {
    if len > MAX {
        return 0;
    }
    // SAFETY: fixed initialized storage, no host calls or threads during run.
    let bytes = unsafe { std::slice::from_raw_parts(input(), len) };
    let Ok(src) = std::str::from_utf8(bytes) else {
        return 0;
    };
    let out = evaluate(src).into_bytes().leak();
    ((out.len() as u64) << 32) | (out.as_ptr() as u32 as u64)
}
