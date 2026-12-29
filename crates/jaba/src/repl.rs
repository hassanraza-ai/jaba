//! Each cell is checked and executed once. Restore typed literal AST nodes
//! rather than concatenating program output into executable source.
use super::*;
use jaba_syntax::{E, S, St, X};
use serde_json::Value;
use std::io::Write;

#[derive(Default)]
struct State {
    declarations: String,
    bindings: Vec<S>,
}
fn literal(t: &str, v: &Value) -> Option<E> {
    Some(E(
        0,
        match t {
            "text" => X::Text(v.as_str()?.to_owned()),
            "int" => X::Num(v.as_i64()?),
            "decimal" => X::Decimal(v.as_i64()?),
            "bool" => X::Bool(v.as_bool()?),
            "char" => X::Char(v.as_str()?.chars().next()?),
            _ => X::Array(
                v.as_array()?
                    .iter()
                    .map(|x| literal(t.strip_prefix('[')?.strip_suffix(']')?, x))
                    .collect::<Option<_>>()?,
            ),
        },
    ))
}
fn invalid() -> io::Error {
    io::Error::other("د تمرين قيمت سم نه دے")
}
impl State {
    fn cell(&mut self, code: &str) -> io::Result<()> {
        let src = format!("{}{code}\n", self.declarations);
        if src.len() > 4194304 {
            return Err(io::Error::other("4 MiB"));
        }
        let report = |d: Error| eprintln!("{}", d.render("تمرين", &src, "normal"));
        let mut ast = match jaba_source::scan(&src).and_then(|(t, w)| {
            w.into_iter().for_each(&report);
            jaba_syntax::parse(t)
        }) {
            Ok(a) => a,
            Err(d) => {
                d.into_iter().for_each(report);
                return Ok(());
            }
        };
        let declarations_only = ast
            .top
            .iter()
            .all(|S(_, s)| matches!(s,St::Bind(_,k,_,_) if k=="ټاکلے"));
        let offset = self.declarations.len();
        if !declarations_only
            && (ast.funcs.iter().any(|f| f.p >= offset)
                || ast
                    .top
                    .iter()
                    .any(|S(p, s)| *p >= offset && matches!(s,St::Bind(_,k,_,_) if k=="ټاکلے")))
        {
            eprintln!("کار يا ثابت په بېل تمرين کښې وليکه");
            return Ok(());
        }
        let first = ast.top.partition_point(|S(p, _)| *p < offset);
        ast.top.splice(first..first, self.bindings.clone());
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("values");
        fs::File::create_new(&path)?;
        let (ir, meta) =
            match jaba_check::check_session(&ast, path.to_str().ok_or_else(invalid)?.into()) {
                Ok(r) => r,
                Err(errors) => {
                    errors.into_iter().for_each(report);
                    return Ok(());
                }
            };
        if declarations_only {
            self.declarations = src;
            return Ok(());
        }
        let c = jaba_codegen::emit(&ir, &src, "تمرين")?;
        let app = dir
            .path()
            .join(format!("cell{}", std::env::consts::EXE_SUFFIX));
        jaba_codegen::build(&c, &app, false)?;
        let status = std::process::Command::new(app)
            .stdin(std::process::Stdio::null())
            .status()?;
        if !status.success() {
            return Ok(());
        }
        if path.metadata()?.len() > 16 * 1024 * 1024 {
            return Err(io::Error::other("16 MiB"));
        }
        let data = fs::read_to_string(path)?;
        let mut lines = data.lines();
        let mut bindings = vec![];
        for (key, mutable, kind) in meta.locals {
            let value: Value =
                serde_json::from_str(lines.next().ok_or_else(invalid)?).map_err(|_| invalid())?;
            if !value.is_null() {
                let expr = literal(&kind, &value).ok_or_else(invalid)?;
                let k = if mutable { "بدلېدونکی" } else { "" };
                bindings.push(S(0, St::Bind(key, k.into(), Some(kind), expr)))
            }
        }
        if lines.next().is_some() {
            return Err(invalid());
        }
        self.bindings = bindings;
        Ok(())
    }
}
pub fn run() -> io::Result<i32> {
    let mut state = State::default();
    let mut block = None::<String>;
    eprintln!("تمرين · :begin :end :reset :quit");
    loop {
        eprint!("{}", if block.is_some() { "... " } else { "ژبه> " });
        io::stderr().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            return Ok(0);
        }
        let code = match line.trim() {
            ":quit" | ":بس" => return Ok(0),
            ":reset" | ":بيا" => {
                state = State::default();
                block = None;
                continue;
            }
            ":begin" | ":پيل" => {
                block = Some(String::new());
                continue;
            }
            ":end" | ":ختم" => block.take().unwrap_or_default(),
            _ if block.is_some() => {
                if let Some(b) = &mut block {
                    b.push_str(&line)
                }
                continue;
            }
            _ => line,
        };
        if !code.trim().is_empty()
            && let Err(e) = state.cell(&code)
        {
            eprintln!("غلطي — {e}")
        }
    }
}
