//! Probes appear only in the private executable built for palatana.
//! Program stdout remains separate from the terminal command stream.
use super::*;
use std::{collections::BTreeSet, ffi::CStr, io};

#[repr(C)]
pub struct Local {
    index: usize,
    name: *const u8,
}
struct Debugger {
    step: bool,
    breaks: BTreeSet<(String, usize)>,
}
thread_local! {
    static DEBUGGER:RefCell<Debugger>=const { RefCell::new(Debugger{step:true,breaks:BTreeSet::new()}) };
}

fn show(d: Data) -> String {
    match d {
        Data::Array(items) => {
            let mut values: Vec<_> = items.iter().take(20).map(Data::render).collect();
            if items.len() > 20 {
                values.push("…".into())
            }
            format!("[{}]", values.join(", "))
        }
        Data::Set(v) => format!("ټولګه ({})", v.len()),
        Data::Dictionary(v) => format!("قاموس ({})", v.len()),
        Data::Record(tag, fields) => format!("جوړښت {tag} ({})", fields.len()),
        Data::Resource(_) => "وسيله".into(),
        value => value.render(),
    }
}
// The debugger needs a preview even for nested or shared containers.
// Limit traversal before rendering. Truncating only the finished string
// would still visit every element and copy unbounded text.
fn preview(data: &Data) -> String {
    fn clipped(text: &str, limit: usize) -> String {
        let mut chars = text.chars();
        let mut value: String = chars.by_ref().take(limit).collect();
        if chars.next().is_some() {
            value.pop();
            value.push('…');
        }
        value
    }
    fn visit(data: &Data, depth: usize, left: &mut usize) -> String {
        if depth > 4 || *left == 0 {
            return "…".into();
        }
        *left -= 1;
        let mut items = Vec::new();
        let next = depth + 1;
        let (open, close, count) = match data {
            Data::Text(text) => {
                let value = clipped(text, if depth == 0 { 512 } else { 64 });
                return if depth == 0 {
                    value
                } else {
                    format!("{value:?}")
                };
            }
            Data::Resource(_) => return "وسيله".into(),
            Data::Array(values) => {
                for value in values.iter().take(8) {
                    items.push(visit(value, next, left));
                }
                ("[", "]", values.len())
            }
            Data::Record(tag, fields) => {
                for value in fields.iter().take(8) {
                    items.push(visit(value, next, left));
                }
                if fields.len() > items.len() {
                    items.push("…".into());
                }
                return format!("جوړښت {tag} ({})", items.join(", "));
            }
            Data::Set(keys) => {
                for key in keys.iter().take(8) {
                    items.push(visit(&key.data(), next, left));
                }
                ("ټولګه {", "}", keys.len())
            }
            Data::Dictionary(values) => {
                for (key, value) in values.iter().take(8) {
                    let k = visit(&key.data(), next, left);
                    let v = visit(value, next, left);
                    items.push(format!("{k}: {v}"));
                }
                ("قاموس {", "}", values.len())
            }
            other => return other.render(),
        };
        if count > items.len() {
            items.push("…".into());
        }
        format!("{open}{}{close}", items.join(", "))
    }
    clipped(&visit(data, 0, &mut 48), 512)
}

impl Debugger {
    fn command(
        &mut self,
        file: &str,
        line: usize,
        lookup: impl Fn(&str) -> Option<Data>,
    ) -> io::Result<i32> {
        if !self.step
            && !self
                .breaks
                .iter()
                .any(|(name, at)| *at == line && std::path::Path::new(file).ends_with(name))
        {
            return Ok(0);
        }
        let mut err = io::stderr().lock();
        writeln!(err, "{file}:{line} — پلټنه")?;
        loop {
            write!(err, "پلټنه> ")?;
            err.flush()?;
            let mut text = String::new();
            if io::stdin().read_line(&mut text)? == 0 {
                return Ok(1);
            }
            let mut words = text.trim().splitn(2, char::is_whitespace);
            let cmd = words.next().unwrap_or("");
            let arg = words.next().unwrap_or("").trim();
            match cmd {
                "q" | "بس" => return Ok(1),
                "c" | "دوام" | "s" | "ګام" => {
                    self.step = matches!(cmd, "s" | "ګام");
                    return Ok(0);
                }
                "b" | "ودرېږه" => {
                    let (name, number) = arg.rsplit_once(':').unwrap_or((file, arg));
                    if let Ok(n @ 1..) = number.parse::<usize>()
                        && !name.is_empty()
                    {
                        self.breaks.insert((name.into(), n));
                        writeln!(err, "+ {name}:{n}")?;
                    } else {
                        writeln!(err, "b [file:]line")?
                    }
                }
                "clear" | "لرې" => self.breaks.clear(),
                "p" | "وښيه" => {
                    if let Some(data) = lookup(arg) {
                        let value = preview(&data);
                        let safe: String = value
                            .chars()
                            .take(512)
                            .flat_map(|x| x.escape_debug())
                            .collect();
                        writeln!(err, "{arg} = {safe}")?;
                    } else {
                        writeln!(err, "«{arg}» نشته")?
                    }
                }
                _ => writeln!(
                    err,
                    "b [file:]line · ودرېږه | s · ګام | p name · وښيه | c · دوام | clear · لرې | q · بس"
                )?,
            }
        }
    }
}

/// # Safety
/// Generated probes pass live, NUL-terminated names and a table of count
/// entries whose indices belong to this frame. No pointer survives the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jb_debug(
    file: *const u8,
    line: usize,
    registers: *const V,
    locals: *const Local,
    count: usize,
    depth: usize,
) -> i32 {
    if tasks::jb_worker().n != 0 {
        return 0;
    }
    // SAFETY: the emitter constructs these arrays from this body's slot map.
    let (file, locals) = unsafe {
        (
            CStr::from_ptr(file.cast()).to_string_lossy(),
            std::slice::from_raw_parts(locals, count),
        )
    };
    let lookup = |name: &str| {
        locals.iter().rev().find_map(|local| {
            // SAFETY: this lookup is synchronous while the generated frame lives.
            unsafe {
                if CStr::from_ptr(local.name.cast()).to_bytes() == name.as_bytes() {
                    read(*registers.add(local.index))
                } else {
                    None
                }
            }
        })
    };
    if std::env::var_os("JABA_DEBUG_PROTOCOL").as_deref() == Some(std::ffi::OsStr::new("1")) {
        return ADAPTER.with_borrow_mut(|state| {
            state
                .probe(&file, line, depth, || {
                    let mut vars = std::collections::BTreeMap::new();
                    for local in locals.iter().rev().take(128) {
                        // SAFETY: the same frame and static names as the terminal lookup.
                        let (name, data) = unsafe {
                            (
                                CStr::from_ptr(local.name.cast()).to_string_lossy(),
                                read(*registers.add(local.index)),
                            )
                        };
                        if let Some(value) = data {
                            vars.entry(name.to_string())
                                .or_insert_with(|| preview(&value));
                        }
                    }
                    serde_json::json!(vars)
                })
                .unwrap_or(1)
        });
    }
    DEBUGGER.with_borrow_mut(|d| d.command(&file, line, lookup).unwrap_or(1))
}

#[unsafe(no_mangle)]
pub extern "C" fn jb_inspect(value: V) -> V {
    if let Some(data) = read(value)
        && writeln!(io::stdout().lock(), "{}", show(data)).is_err()
    {
        return fault(5);
    }
    EMPTY
}

fn capture(data: &Data) -> Option<serde_json::Value> {
    use serde_json::{Value, json};
    Some(match data {
        Data::Int(x) | Data::Decimal(x) => json!(x),
        Data::Text(x) => json!(x.as_ref()),
        Data::Char(x) => json!(x),
        Data::Bool(x) => json!(x),
        Data::Array(xs) => Value::Array(xs.iter().map(capture).collect::<Option<_>>()?),
        _ => return None,
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_snapshot(path: V, value: V) -> V {
    let Some(Data::Text(path)) = read(path) else {
        return fault(9);
    };
    let result = if value.tag == 0 {
        serde_json::Value::Null
    } else if let Some(v) = read(value).as_ref().and_then(capture) {
        v
    } else {
        return fault(9);
    };
    let file = std::fs::OpenOptions::new().append(true).open(path.as_ref());
    if file.and_then(|mut f| writeln!(f, "{result}")).is_err() {
        return fault(5);
    }
    EMPTY
}

// Private line protocol for an explicitly launched debug session. Frames
// contain owned display values, never addresses into the generated program.
#[derive(Default)]
struct Adapter {
    frames: Vec<serde_json::Value>,
    max_depth: Option<usize>,
    breaks: Vec<(String, usize)>,
}
thread_local! {static ADAPTER:RefCell<Adapter>=RefCell::new(Adapter::default());}
impl Adapter {
    fn probe(
        &mut self,
        file: &str,
        line: usize,
        depth: usize,
        locals: impl FnOnce() -> serde_json::Value,
    ) -> io::Result<i32> {
        use serde_json::{Value, json};
        let initial = self.frames.is_empty();
        self.frames.resize(depth, Value::Null);
        self.frames[depth - 1] = json!({"file":file,"line":line,"locals":locals()});
        let hit = self.breaks.iter().any(|(path, n)| {
            *n == line
                && (std::path::Path::new(path).ends_with(file)
                    || std::path::Path::new(file).ends_with(path))
        });
        if !initial && !hit && self.max_depth.is_none_or(|n| depth > n) {
            return Ok(0);
        }
        let reason = if initial {
            "entry"
        } else if hit {
            "breakpoint"
        } else {
            "step"
        };
        eprintln!("@jaba {}", json!({"reason":reason,"frames":self.frames}));
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let req: Value = serde_json::from_str(&input)?;
        self.breaks = serde_json::from_value(req["breaks"].clone())?;
        self.max_depth = match req["command"].as_str() {
            Some("continue") => None,
            Some("next") => Some(depth),
            Some("stepIn") => Some(usize::MAX),
            Some("stepOut") => Some(depth - 1),
            _ => return Ok(1),
        };
        Ok(0)
    }
}
