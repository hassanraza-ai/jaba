//! Single-use, import-free WebAssembly worker. The frontend and checked IR
//! share the native compiler's rules. All files are in memory for one run.
#![cfg(target_arch = "wasm32")]
use jaba_catalog::{ENTRIES, Operation::*};
use jaba_ir::*;
use jaba_runtime::{Data as Value, practice};
use serde_json::{Value as Json, json};
use std::collections::BTreeMap;
use std::{collections::HashMap, rc::Rc};
use unicode_segmentation::UnicodeSegmentation;
type Result<T> = std::result::Result<T, u32>;
const LIMIT: u32 = 6501;
const UNSUPPORTED: u32 = 6502;
const BUG: u32 = 9001;
const MAX: usize = 65536;

use Value::*;
fn literal(x: &Lit) -> Value {
    match x {
        Lit::Int(n) => Int(*n),
        Lit::Bool(v) => Bool(*v),
        Lit::Decimal(n) => Decimal(*n),
        Lit::Text(s) => Text(s.as_ref().into()),
        Lit::Char(c) => Char(*c),
        Lit::Unit => unit(),
    }
}
fn unit() -> Value {
    Record(-1, Rc::from([]))
}
fn maybe(v: Option<Value>) -> Value {
    Record(i64::from(v.is_none()), v.into_iter().collect())
}
fn ok(v: Value) -> Value {
    Record(0, Rc::from([v]))
}
fn error(s: &str) -> Value {
    Record(1, Rc::from([Text(s.into())]))
}
fn number(x: &Value) -> Result<i64> {
    match x {
        Int(n) | Decimal(n) => Ok(*n),
        Char(c) => Ok(*c as i64),
        _ => Err(BUG),
    }
}
fn at(xs: &[Value], idx: &Value) -> Result<Value> {
    xs.get(usize::try_from(number(idx)?).map_err(|_| 5004u32)?)
        .cloned()
        .ok_or(5004)
}
fn binary(op: &str, x: &Value, y: &Value) -> Result<Value> {
    match op {
        "==" => return Ok(Bool(x == y)),
        "!=" => return Ok(Bool(x != y)),
        _ => {}
    }
    let (a, b) = (number(x)?, number(y)?);
    match op {
        "<" => return Ok(Bool(a < b)),
        ">" => return Ok(Bool(a > b)),
        "<=" => return Ok(Bool(a <= b)),
        ">=" => return Ok(Bool(a >= b)),
        _ => {}
    }
    if matches!(x, Decimal(_)) {
        let sign = if op == "**" { b'^' } else { op.as_bytes()[0] };
        return jaba_decimal::calculate(sign, a, b)
            .map(Decimal)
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
    .map(Int)
    .ok_or(5001)
}

struct Machine<'a> {
    pr: &'a Program,
    output: String,
    available: usize,
    pos: usize,
    stdin: std::str::Lines<'a>,
    files: BTreeMap<String, String>,
    stop: Option<usize>,
    steps: usize,
    frames: Vec<(usize, usize, Json)>,
    breaks: Option<BTreeMap<usize, usize>>,
}
type Slots = HashMap<Id, Value>;
fn locals(body: &Body, slots: &Slots) -> Json {
    fn brief(value: &Value) -> String {
        match value {
            Array(a) => format!("{} items", a.len()),
            Record(tag, _) => format!("variant {tag}"),
            Set(s) => format!("{} items", s.len()),
            Dictionary(d) => format!("{} keys", d.len()),
            Text(t) => t.chars().take(120).collect(),
            _ => value.render(),
        }
    }
    Json::Array(
        body.locals
            .iter()
            .filter_map(|(id, name)| {
                let value = slots.get(id)?;
                let text = if let Array(items) = value {
                    let preview = items
                        .iter()
                        .take(10)
                        .map(brief)
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("[{preview}]")
                } else {
                    brief(value)
                };
                Some(json!([name, text.chars().take(120).collect::<String>()]))
            })
            .take(32)
            .collect(),
    )
}

impl Machine<'_> {
    fn charge(&mut self, n: usize) -> Result<()> {
        self.available = self.available.checked_sub(n).ok_or(LIMIT)?;
        Ok(())
    }
    fn call(&mut self, idx: usize, args: Vec<Option<Value>>, depth: usize) -> Result<Value> {
        if depth >= 96 {
            return Err(5008);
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
            if self.stop.is_some()
                && let Ok(n) = body.statements.binary_search_by_key(&pc, |v| v.0)
            {
                let pos = body.statements[n].1;
                let matches = self.breaks.as_ref().is_none_or(|points| {
                    points
                        .range(..=pos)
                        .next_back()
                        .is_some_and(|(_, end)| pos < *end)
                });
                if self.steps >= self.stop.unwrap_or_default() && matches {
                    self.pos = pos;
                    self.frames.push((idx, pos, locals(body, &slots)));
                    return Err(0);
                }
                self.steps += 1;
            }
            pc += 1;
            match s {
                Inst::Set(id, op) => {
                    let value = match self.eval(op, &slots, self.pr.types[*id], depth) {
                        Err(0) => {
                            if self.frames.len() < 24 {
                                self.frames.push((idx, *p, locals(body, &slots)));
                            }
                            return Err(0);
                        }
                        other => other?,
                    };
                    slots.insert(*id, value);
                }
                Inst::Drop(id) => {
                    slots.remove(id);
                }
                Inst::Jump(k) => pc = labels[k],
                Inst::False(id, k) if slots[id] == Bool(false) => pc = labels[k],
                Inst::Supplied(i, k) if args[*i].is_some() => pc = labels[k],
                Inst::Trap => return Err(BUG),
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
            Op::Literal(x) => literal(x),
            Op::Unary("!", i) => Bool(s[i] == Bool(false)),
            Op::Unary(_, i) => {
                binary("-", &if ty == DECIMAL { Decimal(0) } else { Int(0) }, &s[i])?
            }
            Op::Binary(o, a, b) => binary(o, &s[a], &s[b])?,
            Op::Call(k, v) => self.call(
                *k,
                v.iter().map(|i| i.map(|id| s[&id].clone())).collect(),
                depth + 1,
            )?,
            Op::Array(ids) => Array(list(ids)),
            Op::Record(tag, ids) => {
                Record(*tag as i64, ids.iter().map(|id| s[id].clone()).collect())
            }
            Op::Index(i, j) => match &s[i] {
                Array(xs) => at(xs, &s[j])?,
                _ => return Err(UNSUPPORTED),
            },
            Op::Format(ids) => {
                let mut text = String::new();
                for i in ids {
                    text.push_str(&s[i].render());
                    if text.len() > MAX {
                        return Err(LIMIT);
                    }
                }
                self.charge(text.len())?;
                Text(text.into())
            }
            Op::Builtin(name, ids) => {
                let args: Vec<_> = ids.iter().map(|i| s[i].clone()).collect();
                self.builtin(name, &args, ty)?
            }
            Op::Apply(k, ids, env) => {
                let prefix = match env {
                    Some((id, n)) => match &s[id] {
                        Record(_, fields) if fields.len() == *n => fields.as_ref(),
                        _ => return Err(BUG),
                    },
                    None => &[],
                };
                self.apply(*k, &s[&ids[0]], &s[&ids[1]], &s[&ids[2]], prefix, depth)?
            }
            _ => return Err(UNSUPPORTED),
        })
    }
    fn line(&mut self) -> Value {
        ok(maybe(self.stdin.next().map(|x| Text(x.into()))))
    }
    fn append(&mut self, s: &str) -> Result<()> {
        if self.output.len() + s.len() > MAX {
            return Err(LIMIT);
        }
        self.output.push_str(s);
        Ok(())
    }
    fn builtin(&mut self, name: &str, args: &[Value], ty: Ty) -> Result<Value> {
        Ok(match (name, args) {
            ("print", [x]) => {
                self.append(&x.render())?;
                self.append("\n")?;
                unit()
            }
            ("len", [Array(xs)]) => Int(xs.len() as i64),
            ("len", [Text(t)]) => Int(t.graphemes(true).count() as i64),
            ("count", [Array(xs), x]) => Int(xs.iter().filter(|v| *v == x).count() as i64),
            ("sum", [Array(xs)]) => {
                let n = xs
                    .iter()
                    .try_fold(0i64, |n, x| n.checked_add(number(x)?).ok_or(5001u32))?;
                if ty == DECIMAL { Decimal(n) } else { Int(n) }
            }
            ("tag", [Record(tag, _)]) => Int(*tag),
            ("field", [Record(_, xs), i]) => at(xs, i)?,
            ("duplicate", [x]) => x.clone(),
            ("input", []) => self.line(),
            ("read_file", [Text(path)]) => self.read(path),
            ("systems", [Int(i), a, b, ..]) => match (ENTRIES[*i as usize].op, a, b) {
                (Prompt, Text(t), _) => {
                    self.append(t)?;
                    self.line()
                }
                (Platform, _, _) => Text("browser-wasm32".into()),
                (Args, _, _) => ok(Array(Default::default())),
                (FileRead, Text(p), _) => self.read(p),
                (FileSize, Text(p), _) => self
                    .files
                    .get(&**p)
                    .map_or_else(|| error("فايل نشته"), |s| ok(Int(s.len() as i64))),
                (op @ (FileWrite | FileAppend), Text(p), Text(t)) => {
                    if p.is_empty()
                        || p.contains(['/', '\\', '\0'])
                        || p.ends_with(".jaba")
                        || p.len() > 120
                    {
                        return Ok(error("د فايل نوم وګوره"));
                    }
                    if self.files.len() >= 32 && !self.files.contains_key(&**p) {
                        return Err(LIMIT);
                    }
                    let size: usize = self.files.values().map(String::len).sum();
                    let item = self.files.entry(p.to_string()).or_default();
                    let mut size = size;
                    if op == FileWrite {
                        size -= item.len();
                        item.clear()
                    }
                    if size + t.len() > MAX {
                        return Err(LIMIT);
                    }
                    item.push_str(t);
                    ok(Int(t.len() as i64))
                }
                (FileList, Text(p), _) if &**p == "." => ok(Array(Rc::new(
                    self.files.keys().map(|k| Text(k.as_str().into())).collect(),
                ))),
                (FileList, _, _) => error("د تمرين د فايلونو لپاره . وليکه"),
                (FileRemove, Text(p), _) => {
                    if self.files.remove(&**p).is_some() {
                        ok(Bool(true))
                    } else {
                        error("فايل نشته")
                    }
                }
                _ => practice::call(name, args)?,
            },
            _ => practice::call(name, args)?,
        })
    }
    fn read(&self, path: &str) -> Value {
        self.files.get(path).map_or_else(
            || error("فايل ونه لوستل شو"),
            |t| ok(Text(t.as_str().into())),
        )
    }
    fn apply(
        &mut self,
        k: usize,
        id: &Value,
        items: &Value,
        param: &Value,
        prefix: &[Value],
        depth: usize,
    ) -> Result<Value> {
        let op = ENTRIES[number(id)? as usize].op;
        let args_with = |values: &[Value]| {
            prefix
                .iter()
                .chain(values)
                .cloned()
                .map(Some)
                .collect::<Vec<_>>()
        };
        let Array(xs) = items else {
            return Err(UNSUPPORTED);
        };
        let mut out = vec![];
        let mut tail = vec![];
        let mut acc = param.clone();
        let limit = if op == TakeMap {
            if number(param)? < 0 {
                return Ok(error("شمېره منفي ده"));
            }
            usize::try_from(number(param)?).unwrap_or(usize::MAX)
        } else {
            xs.len()
        };
        if op == SortBy {
            out = xs.to_vec();
            let mut temp = out.clone();
            let mut width = 1;
            while width < out.len() {
                for (src, dest) in out.chunks(2 * width).zip(temp.chunks_mut(2 * width)) {
                    let (mut a, mut b) = src.split_at(width.min(src.len()));
                    for slot in dest {
                        let right = a.is_empty()
                            || (!b.is_empty()
                                && self.call(
                                    k,
                                    args_with(&[b[0].clone(), a[0].clone()]),
                                    depth + 1,
                                )? == Bool(true));
                        let side = if right { &mut b } else { &mut a };
                        *slot = side[0].clone();
                        *side = &side[1..];
                    }
                }
                std::mem::swap(&mut out, &mut temp);
                width *= 2;
            }
            return Ok(Array(out.into()));
        }
        for x in xs.iter().take(limit) {
            let args = if op == Fold {
                args_with(&[acc.clone(), x.clone()])
            } else {
                args_with(std::slice::from_ref(x))
            };
            let y = self.call(k, args, depth + 1)?;
            match op {
                Map | TakeMap => out.push(y),
                Filter | Partition => {
                    if y == Bool(true) {
                        out.push(x.clone())
                    } else if op == Partition {
                        tail.push(x.clone())
                    }
                }
                Fold => acc = y,
                _ => return Err(UNSUPPORTED),
            }
        }
        if op == Fold {
            return Ok(acc);
        }
        out.extend(tail);
        let v = Array(out.into());
        Ok(if op == TakeMap { ok(v) } else { v })
    }
}

// Resolve call sites from checked IR. Aliases and local modules can shadow
// public spellings. Never infer a capability by scanning the source text.
fn library_calls(pr: &Program, sources: &jaba_project::Sources) -> Vec<Json> {
    let mut calls = BTreeMap::new();
    for body in &pr.bodies {
        let mut literals = HashMap::new();
        for (pos, inst) in &body.code {
            let ids = match inst {
                Inst::Set(reg, Op::Literal(Lit::Int(value))) => {
                    literals.insert(*reg, *value);
                    continue;
                }
                Inst::Set(_, Op::Apply(_, ids, _)) => ids,
                Inst::Set(_, Op::Builtin(group, ids))
                    if matches!(
                        *group,
                        "systems"
                            | "formats"
                            | "binary"
                            | "database"
                            | "network"
                            | "web"
                            | "socket"
                            | "quality"
                            | "graphics"
                            | "devices"
                            | "sound"
                            | "standard"
                    ) =>
                {
                    ids
                }
                _ => continue,
            };
            let Some(&index) = ids.first().and_then(|id| literals.get(id)) else {
                continue;
            };
            let Some(entry) = ENTRIES.get(index as usize) else {
                continue;
            };
            let Some((base, path, src)) = sources.files.iter().rev().find(|(b, _, _)| b <= pos)
            else {
                continue;
            };
            let (line, column) = jaba_source::loc(src, pos - base);
            calls.insert(
                (*pos, index),
                json!({"id":index,"module":entry.module,"name":entry.name,
                "path":path,"line":line,"column":column}),
            );
        }
    }
    calls.into_values().collect()
}

fn evaluate(request: Json) -> Json {
    let mode = request["mode"].as_str().unwrap_or("run");
    // Validate again at the engine boundary. Editor limits alone do not
    // protect a worker receiving an older or malformed request.
    let invalid = || json!({"error":"J6501 — د تمرين پروژه وګوره · Check the project."});
    let Some(files) = request["files"].as_object() else {
        return invalid();
    };
    let stdin = match request.get("stdin") {
        None => "",
        Some(Json::String(input)) => input.as_str(),
        _ => return invalid(),
    };
    if files.len() > 32 || stdin.len() > MAX {
        return json!({"error":"J6501 — 32 files · 64 KiB input"});
    }
    let mut sources = jaba_project::Sources::default();
    let mut data = BTreeMap::new();
    let mut size = 0;
    for (name, v) in files {
        let Some(src) = v.as_str() else {
            return invalid();
        };
        size += src.len();
        if size > MAX {
            return json!({"error":"J6501 — 64 KiB"});
        }
        if name.ends_with(".jaba") {
            sources
                .overlays
                .insert(format!("src/{name}").into(), src.to_owned());
        } else {
            data.insert(name.clone(), src.to_owned());
        }
    }
    if mode == "format" {
        let Some(name) = request["file"].as_str() else {
            return invalid();
        };
        let Some(src) = files.get(name).and_then(Json::as_str) else {
            return invalid();
        };
        return match jaba_source::scan(src) {
            Ok((ts, _)) => match jaba_source::formatted(src, &ts) {
                Ok(s) => json!({"formatted":s}),
                Err(e) => json!({"error":e.to_string()}),
            },
            Err(es) => json!({"error":es[0].render(name,src,"normal")}),
        };
    }
    let checked = sources
        .parse_virtual()
        .and_then(|ast| jaba_check::check_all(&ast));
    let pr = match checked {
        Ok(pr) => pr,
        Err(ds) if mode == "diagnostics" => {
            let diagnostics = ds
                .into_iter()
                .take(5)
                .map(|e| sources.render(e, "machine"))
                .collect::<Vec<_>>();
            return json!({"diagnostics":diagnostics});
        }
        Err(ds) => {
            let first = ds.first().map(|e| sources.render(e.clone(), "machine"));
            let errors = ds
                .into_iter()
                .take(5)
                .map(|e| sources.render(e, "normal"))
                .collect::<Vec<_>>();
            return json!({"error":errors.join("\n"),"first":first});
        }
    };
    if mode == "diagnostics" {
        return json!({"diagnostics":[]});
    }
    let calls = library_calls(&pr, &sources);
    if mode == "check" {
        return json!({"output":"سم دے · Check passed","calls":calls});
    }
    let Some(entry) = pr.entry else {
        return json!({"error":"J2012 شروع يا يوه چلېدونکې کرښه وليکه"});
    };
    let breaks = request["breakpoints"].as_array().map(|points| {
        let mut spans = BTreeMap::new();
        for (base, path, src) in &sources.files {
            let name = path.strip_prefix("src/").unwrap_or(path);
            let mut offset = *base;
            for (i, line) in src.split_inclusive('\n').enumerate() {
                if points.iter().take(64).any(|p| {
                    p["file"].as_str() == Some(name) && p["line"].as_u64() == Some(i as u64 + 1)
                }) {
                    spans.insert(offset, offset + line.len());
                }
                offset += line.len();
            }
        }
        spans
    });
    let mut vm = Machine {
        pr: &pr,
        output: String::new(),
        available: 200_000,
        pos: 0,
        stdin: stdin.lines(),
        files: data,
        stop: request["step"].as_u64().map(|v| v as usize),
        steps: 0,
        frames: vec![],
        breaks,
    };
    let mut result = json!({"calls":calls});
    if let Err(code) = vm.call(entry, vec![], 0) {
        let (base, path, src) = sources
            .files
            .iter()
            .rev()
            .find(|(base, _, _)| *base <= vm.pos)
            .unwrap();
        let (line, col) = jaba_source::loc(src, vm.pos - base);
        if code == 0 {
            let stack = vm
                .frames
                .iter()
                .filter_map(|(idx, pos, vars)| {
                    let (base, path, src) =
                        sources.files.iter().rev().find(|(b, _, _)| b <= pos)?;
                    let (line, column) = jaba_source::loc(src, pos - base);
                    Some(json!({"path":path,"line":line,"column":column,"body":idx,"vars":vars}))
                })
                .collect::<Vec<_>>();
            result["paused"] = json!({"path":path,"line":line,"vars":vm.frames[0].2,
                                      "step":vm.steps,"stack":stack});
        } else {
            let message = match code {
                5001 => "شمېره د حد نه زياته ده",
                5002 => "په صفر تقسيم نه کېږي",
                5003 => "منفي طاقت نه شي کارېدے",
                5004 => "دا ځاے په لړۍ کښې نشته",
                5006 => "اعشاري شمېرې وګوره",
                5008 => "کار ډېر ځله ځان راغوښتے دے · Reduce call depth.",
                LIMIT => "د تمرين حد ختم شو",
                UNSUPPORTED => "دا کار په خپل کمپيوټر وچلوه · Use native Jaba for this operation.",
                _ => "غلطي",
            };
            result["error"] = json!(format!("{path}:{line}:{col} J{code} — {message}"));
        }
    }
    result["output"] = json!(vm.output);
    result["files"] = json!(vm.files);
    result
}

const CAP: usize = 512 * 1024;
thread_local! {
    static OUTPUT: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}
#[unsafe(no_mangle)]
pub extern "C" fn input_capacity() -> usize {
    CAP
}
static mut INPUT: [u8; CAP] = [0; CAP];
#[unsafe(no_mangle)]
pub extern "C" fn input() -> *mut u8 {
    (&raw mut INPUT).cast()
}
/// # Safety
/// Copy at most input_capacity() bytes of JSON to input() before calling.
/// Do not access memory concurrently. Copy the reply before the next run.
/// The site creates a fresh worker per request for isolation.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn run(len: usize) -> u64 {
    if len > CAP {
        return 0;
    }
    // SAFETY: fixed initialized storage, no host calls or threads during run.
    let bytes = unsafe { std::slice::from_raw_parts(input(), len) };
    let Ok(request) = serde_json::from_slice(bytes) else {
        return 0;
    };
    OUTPUT.with_borrow_mut(|out| {
        out.clear();
        if serde_json::to_writer(&mut *out, &evaluate(request)).is_err() {
            return 0;
        }
        ((out.len() as u64) << 32) | (out.as_ptr() as u32 as u64)
    })
}
