//! Terminal tools share compiler tokens and source positions. No server,
//! editor, build hook or network request is needed.
use super::*;
use jaba_source::{Token, scan};
use std::{io::Write, path::Path, process::Command};
type Result<T> = io::Result<T>;
pub(super) fn files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut todo = vec![dir.to_path_buf()];
    let mut out = vec![];
    let mut count = 0;
    while let Some(d) = todo.pop() {
        if d.is_symlink() {
            return Err(io::Error::other("اصلي لاره وکاروه"));
        }
        for entry in fs::read_dir(d)? {
            count += 1;
            let path = entry?.path();
            if count > 4096 || path.is_symlink() {
                return Err(io::Error::other("د فايلونو لاره وګوره"));
            }
            if path.is_dir() {
                todo.push(path)
            } else if path.extension().is_some_and(|e| e == "jaba") {
                out.push(path)
            }
        }
    }
    out.sort();
    Ok(out)
}
pub(super) fn replace(path: &Path, src: &str) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut output = tempfile::NamedTempFile::new_in(parent)?;
    output.write_all(src.as_bytes())?;
    if path.try_exists()? {
        output
            .as_file()
            .set_permissions(path.metadata()?.permissions())?
    }
    output.persist(path).map_err(|e| e.error)?;
    Ok(())
}
pub(super) fn formatted(src: &str, tokens: &[Token]) -> Result<String> {
    let mut out = String::new();
    let mut cursor = 0;
    for t in tokens {
        // Only touch the horizontal gaps adjacent to known operators. The
        // original UTF-8 spelling survives digit and identifier normalization.
        let (before, after) = match t.s.as_str() {
            "=" | "==" | "!=" | ">=" | "<=" | ">" | "<" | "+" | "*" | "/" | "%" | "**" | "->" => {
                (true, true)
            }
            "," | ":" => (false, true),
            _ => continue,
        };
        let end = t.p
            + if src[t.p..].starts_with('،') {
                2
            } else {
                t.s.len()
            };
        let left = &src[cursor..t.p];
        if before && !left.trim_end_matches(' ').ends_with('\n') && !left.trim().is_empty() {
            out.push_str(left.trim_end_matches(' '));
            out.push(' ');
        } else {
            out.push_str(left)
        }
        out.push_str(&src[t.p..end]);
        let right = src[end..].trim_start_matches(' ');
        if after && !right.is_empty() && !right.starts_with(['\r', '\n', ')', ']']) {
            out.push(' ')
        }
        cursor = src.len() - right.len();
    }
    out.push_str(&src[cursor..]);
    let newline = if src.contains("\r\n") { "\r\n" } else { "\n" };
    let mut text = String::new();
    for line in out.lines() {
        text.push_str(line.trim_end_matches([' ', '\t']));
        text.push_str(newline);
    }
    let same = scan(&text).is_ok_and(|(ts, _)| {
        ts.len() == tokens.len()
            && ts
                .iter()
                .zip(tokens)
                .all(|(a, b)| a.s == b.s && a.doc == b.doc)
    });
    if !same {
        return Err(io::Error::other("J6100 د عبارت معنا بدلېږي، فايل پاتې شو"));
    }
    Ok(text)
}
fn lint(tokens: &[Token]) -> Vec<Error> {
    let mut warnings = vec![];
    for (i, t) in tokens.iter().enumerate() {
        let rest = &tokens[i + 1..];
        if t.s == "ښکاره"
            && t.doc.is_empty()
            && rest
                .first()
                .is_some_and(|a| matches!(a.s.as_str(), "کار_وکړه" | "جوړ_کړه" | "انتخاب"))
        {
            warnings.push(
                err(t.p, 6101, "د ښکاره کار يا قسم پېژندنه نشته")
                    .hint("په مخکنۍ کرښه ## او پېژندنه وليکه")
                    .warn(),
            )
        }
        if t.s == "بدلېدونکی" && rest.len() >= 2 {
            let n = &rest[0].s;
            if !rest
                .iter()
                .take_while(|a| a.s != "<nl>")
                .any(|a| a.s == "حواله")
                && !rest[1..]
                    .windows(2)
                    .any(|w| w[0].s == *n && matches!(w[1].s.as_str(), "=" | "برابر"))
                && !rest[1..].windows(3).any(|w| {
                    matches!(
                        w[0].s.as_str(),
                        "حواله" | "ترتيب_کړه" | "سرچپه_کړه" | "ورزيات_کړه"
                    ) && w[2].s == *n
                })
            {
                warnings.push(
                    err(t.p, 6102, "دا قيمت نه بدلېږي")
                        .hint("بدلېدونکی لرې کړه")
                        .warn(),
                )
            }
        }
        if warnings.len() == 20 {
            break;
        }
    }
    warnings
}
fn html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
const MARKER: &str = "<!doctype html><!-- jaba-api -->";
fn document(path: &Path, src: &str, tokens: &[Token], out: &mut String) {
    let mut started = false;
    for (i, t) in tokens.iter().enumerate() {
        if t.s != "ښکاره"
            || !tokens
                .get(i + 1)
                .is_some_and(|a| matches!(a.s.as_str(), "کار_وکړه" | "جوړ_کړه" | "انتخاب"))
        {
            continue;
        }
        if !started {
            out.push_str(&format!(
                "<h2><bdi>{}</bdi></h2>",
                html(&path.display().to_string())
            ));
            started = true
        }
        let end = tokens[i..]
            .iter()
            .find(|n| n.s == "<nl>")
            .map_or(src.len(), |n| n.p);
        out.push_str(&format!(
            "<article><pre dir=auto>{}</pre><p dir=auto>{}</p></article>",
            html(src[t.p..end].trim()),
            html(&t.doc)
        ));
    }
}
pub fn tools(action: &str, file: Option<String>, check: bool, mode: &str) -> Result<i32> {
    let paths = if let Some(path) = file {
        vec![PathBuf::from(path)]
    } else {
        jaba_project::Project::open(Path::new("."))?;
        let mut list = files(Path::new("src"))?;
        if action != "docs" && Path::new("tests").exists() {
            list.extend(files(Path::new("tests"))?)
        }
        list
    };
    let mut failed = false;
    let mut writes = vec![];
    let mut page = format!(
        "{MARKER}<html lang=ps><meta charset=utf-8><meta name=viewport content='width=device-width,initial-scale=1'><title>Jaba · سندونه</title><style>body{{max-width:52rem;margin:auto;padding:2rem;font:1.15rem/1.6 system-ui;color:#193943}}article{{border-top:1px solid #acc}}pre{{white-space:pre-wrap;background:#edf6f4;padding:1rem}}p{{white-space:pre-wrap}}</style><main><h1>ژبه · سندونه</h1>"
    );
    for path in paths {
        if path.is_symlink() || !path.is_file() || path.metadata()?.len() > 4194304 {
            return Err(io::Error::other("د فايل لاره او کچه وګوره"));
        }
        let src = fs::read_to_string(&path)?;
        let name = path.to_string_lossy();
        let (ts, mut warnings) = match scan(&src) {
            Ok(pair) => pair,
            Err(errors) => {
                for d in errors {
                    eprintln!("{}", d.render(&name, &src, mode))
                }
                return Ok(1);
            }
        };
        match action {
            "fmt" => {
                let new = formatted(&src, &ts)?;
                if new != src {
                    if check {
                        eprintln!("{name}");
                        failed = true
                    } else {
                        writes.push((path, new))
                    }
                }
            }
            "lint" => {
                warnings.extend(lint(&ts));
                for d in warnings {
                    eprintln!("{}", d.render(&name, &src, mode));
                    failed = true
                }
            }
            _ => document(&path, &src, &ts, &mut page),
        }
    }
    for (path, text) in writes {
        replace(&path, &text)?
    }
    if action == "docs" {
        let dir = Path::new("jaba-api");
        if dir.is_symlink() {
            return Err(io::Error::other("د سندونو لاره وګوره"));
        }
        fs::create_dir_all(dir)?;
        let target = dir.join("index.html");
        if target.is_symlink()
            || target.try_exists()? && !fs::read_to_string(&target)?.starts_with(MARKER)
        {
            return Err(io::Error::other("د سندونو په ځاے بل فايل شته"));
        }
        page.push_str("</main></html>");
        replace(&target, &page)?;
        println!("{}", target.display())
    }
    Ok(i32::from(failed))
}
pub fn tests(locked: bool, opt: bool, mode: &str) -> Result<i32> {
    let mut project = jaba_project::Project::open(Path::new("."))?;
    let deps = project.packages(locked)?;
    let tests = files(Path::new("tests"))?;
    if tests.is_empty() {
        return Err(io::Error::other("tests کښې .jaba فايل وليکه"));
    }
    let tmp = tempfile::tempdir()?;
    let mut failed = false;
    for (i, path) in tests.iter().enumerate() {
        project.entry = path.canonicalize()?;
        let mut sources = jaba_project::Sources::default();
        let result = project
            .parse(&mut sources, &deps)
            .and_then(|ast| jaba_check::check_all(&ast));
        let ir = match result {
            Ok(ir) => ir,
            Err(errors) => {
                for d in errors {
                    eprintln!("{}", sources.render(d, mode))
                }
                failed = true;
                continue;
            }
        };
        let inputs: Vec<_> = sources
            .files
            .iter()
            .map(|(base, path, src)| (*base, path.as_str(), src.as_str()))
            .collect();
        let code = jaba_codegen::emit_files(&ir, &inputs)?;
        let exe = tmp
            .path()
            .join(format!("{i}{}", std::env::consts::EXE_SUFFIX));
        jaba_codegen::build(&code, &exe, opt)?;
        let output = Command::new(exe).output()?;
        let expected = path.with_extension("stdout");
        let ok = output.status.success()
            && (!expected.try_exists()? || fs::read(expected)? == output.stdout);
        if !ok {
            failed = true;
            eprintln!(
                "{} — غلطي\n{}{}",
                path.display(),
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        } else {
            println!("{} — سم", path.display())
        }
    }
    Ok(i32::from(failed))
}
