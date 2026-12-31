//! Opt-in project loop. One command per line, one JSON reply. Re-resolve
//! imports and offline dependencies even on a hit. Never run project code.
use jaba_project::{ModuleCache, Project, Sources};
use serde_json::{Value, json};
use std::io::{self, BufRead, Read, Write};

#[derive(PartialEq)]
struct Snapshot {
    files: Vec<(usize, String, String)>,
    manifest: Vec<u8>,
    lock: Vec<u8>,
    foreign: Vec<jaba_catalog::Foreign>,
}

struct Checked {
    snapshot: Snapshot,
    ir: jaba_ir::Program,
    build: jaba_codegen::BuildSession,
}

#[derive(Default)]
struct Session {
    modules: ModuleCache,
    last: Option<Checked>,
}

impl Session {
    fn request(&mut self, build: bool, release: bool, locked: bool) -> io::Result<Value> {
        let old = self.last.take();
        let project = Project::open(std::path::Path::new("."))?;
        let packages = project.packages(locked)?;
        let mut src = Sources::default();
        src.cache = Some(std::mem::take(&mut self.modules));
        let ast = project.parse(&mut src, &packages);
        self.modules = src.cache.take().unwrap_or_default();
        let warnings = std::mem::take(&mut src.warnings);
        let mut diagnostics = vec![];
        let report = |d: jaba_source::Error| {
            let message = if src.files.is_empty() {
                d.render("jaba.toml", "", "machine")
            } else {
                src.render(d, "machine")
            };
            serde_json::from_str::<Value>(&message).expect("machine diagnostic")
        };
        diagnostics.extend(warnings.into_iter().map(report));
        let failure = |mut errors: Vec<jaba_source::Error>, mut messages: Vec<Value>| {
            errors.sort_by_key(|e| e.p);
            messages.extend(errors.into_iter().take(20).map(report));
            json!({"ok":false,"diagnostics":messages})
        };
        let ast = match ast {
            Ok(ast) => ast,
            Err(e) => return Ok(failure(e, diagnostics)),
        };
        let lock = project.root.join("jaba.lock");
        let lock = if lock.try_exists()? {
            std::fs::read(lock)?
        } else {
            vec![]
        };
        let manifest = serde_json::to_vec(&project.manifest)?;
        let hit = old.as_ref().is_some_and(|entry| {
            let s = &entry.snapshot;
            s.files == src.files
                && s.manifest == manifest
                && s.lock == lock
                && s.foreign == ast.foreign
        });
        let mut checked = if let Some(entry) = old.filter(|_| hit) {
            entry
        } else {
            let ir = match jaba_check::check_all(&ast) {
                Ok(ir) => ir,
                Err(e) => return Ok(failure(e, diagnostics)),
            };
            Checked {
                snapshot: Snapshot {
                    files: src.files,
                    manifest,
                    lock,
                    foreign: ast.foreign,
                },
                ir,
                build: Default::default(),
            }
        };
        let mut reused = None;
        if build {
            let files: Vec<_> = checked
                .snapshot
                .files
                .iter()
                .map(|(base, path, text)| (*base, path.as_str(), text.as_str()))
                .collect();
            let c = jaba_codegen::emit_files(&checked.ir, &files)?;
            reused = Some(checked.build.build(&c, &project.output(), release)?);
        }
        self.last = Some(checked);
        Ok(json!({"ok":true,"reuse_check":hit,"reuse_build":reused,"diagnostics":diagnostics}))
    }
}

pub fn run() -> io::Result<i32> {
    let mut session = Session::default();
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    loop {
        let mut line = String::new();
        if input.by_ref().take(256).read_line(&mut line)? == 0 {
            break;
        }
        if line.len() == 256 {
            return Err(io::Error::other("ډېر اوږد امر"));
        }
        let (cmd, locked) = line
            .trim()
            .strip_suffix(" --locked")
            .map_or((line.trim(), false), |s| (s, true));
        let response = match cmd {
            "بس" | "bas" => break,
            "وګوره" | "wagora" => session.request(false, false, locked),
            "جوړ کړه" | "jor kra" => session.request(true, false, locked),
            "جوړ کړه --release" | "jor kra --release" => session.request(true, true, locked),
            _ => Err(io::Error::other("وګوره | جوړ کړه | بس")),
        }
        .unwrap_or_else(|e| json!({"ok":false,"error":e.to_string()}));
        writeln!(output, "{response}")?;
        output.flush()?;
    }
    Ok(0)
}
