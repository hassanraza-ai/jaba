//! Inspect this installation without loading the current project or starting an editor.
use crate::DISTRIBUTION;
use serde_json::{Value, json};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub(super) use jaba_codegen::is_executable as executable;

fn find(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    let file = format!("{name}{}", env::consts::EXE_SUFFIX);
    dirs.iter().map(|d| d.join(&file)).find(|p| executable(p))
}

// A PATH entry is not trusted. Read only bounded, regular kit metadata.
// Never execute a second compiler to learn its version.
fn candidate_version(exe: &Path) -> Option<String> {
    let bin = exe.parent()?;
    if !bin.ends_with("bin") {
        return None;
    }
    let file = bin.parent()?.join("jaba-kit.json");
    let meta = file.symlink_metadata().ok()?;
    if !meta.is_file() || meta.len() > 8 * 1024 * 1024 {
        return None;
    }
    let data: Value = serde_json::from_slice(&fs::read(file).ok()?).ok()?;
    let version = data["compiler"].as_str()?;
    (!version.is_empty()
        && version.len() <= 64
        && version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b)))
    .then(|| version.to_owned())
}

fn candidates(dirs: &[PathBuf], exe: &Path, paths: bool) -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    let mut list = Vec::new();
    for dir in dirs {
        let file = dir.join(format!("jaba{}", env::consts::EXE_SUFFIX));
        let stale = file.is_symlink() && !file.exists();
        if !stale && !executable(&file) {
            continue;
        }
        let path = file.canonicalize().unwrap_or(file);
        if !seen.insert(path.clone()) {
            continue;
        }
        let current = path == exe;
        let version = if current {
            Some(DISTRIBUTION.to_string())
        } else if stale {
            None
        } else {
            candidate_version(&path)
        };
        let status = if stale {
            "stale"
        } else if current {
            "current"
        } else if version.is_some() {
            "other-kit"
        } else {
            "unknown"
        };
        let mut item = json!({"status":status, "declared_version":version});
        if paths {
            item["path"] = json!(path);
        }
        list.push(item);
    }
    list
}

fn probe(exe: &Path, dirs: &[PathBuf]) -> io::Result<Option<&'static str>> {
    let tmp = tempfile::tempdir()?;
    fs::write(tmp.path().join("hello.jaba"), "وليکه(\"سلام دنيا\")\n")?;
    let status = Command::new(exe)
        .args(["jor", "kra", "hello.jaba", "-o", "hello"])
        .env("PATH", env::join_paths(dirs).map_err(io::Error::other)?)
        .current_dir(tmp.path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()?;
    if status.status.success()
        && tmp
            .path()
            .join(format!("hello{}", env::consts::EXE_SUFFIX))
            .is_file()
    {
        return Ok(None);
    }
    // Keep machine paths out of the normal report.
    let reason = String::from_utf8_lossy(&status.stderr);
    Ok(Some(
        if reason.contains("file not found") || reason.contains("cannot open include") {
            "د C سرليکونه او SDK وګوره. Check the C headers and SDK."
        } else if reason.contains("linker") || reason.contains("ld:") || reason.contains("link.exe")
        {
            "لينکر او کتابتونونه وګوره. Check the linker and system libraries."
        } else {
            "لنډمهاله فولډر او لينکر وګوره. Check the temporary folder and linker."
        },
    ))
}

fn repair() -> &'static str {
    if cfg!(windows) {
        "د C++ وسيلې نصب کړه. In Visual Studio Installer select Desktop development with C++, MSVC x64, Windows SDK and Clang. Open an x64 developer shell."
    } else if cfg!(target_os = "macos") {
        "د Xcode وسيلې نصب کړه. Install Command Line Tools with xcode-select --install."
    } else {
        "د جوړولو وسيلې نصب کړه. Ubuntu 24.04: sudo apt install clang-18 build-essential"
    }
}

pub fn run(args: impl Iterator<Item = String>) -> io::Result<i32> {
    let (mut native, mut machine, mut paths) = (false, false, false);
    for arg in args {
        match arg.as_str() {
            "--native" => native = true,
            "--json" => machine = true,
            "--show-paths" => paths = true,
            _ => {
                return Err(io::Error::other(
                    "jaba halat [--native] [--json] [--show-paths]",
                ));
            }
        }
    }
    let exe = env::current_exe()?.canonicalize()?;
    let dirs: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .collect();
    let tools = jaba_codegen::native_inputs()?;
    let driver = tools.name();
    let runtime = tools.runtime.as_ref();
    let selected = find(&dirs, "jaba").and_then(|p| p.canonicalize().ok());
    let on_path = match &selected {
        None => "missing",
        Some(p) if p == &exe => "current",
        Some(_) => "different",
    };
    let cc = tools.driver.as_ref();
    let mut linked = None;
    let mut issues = Vec::new();
    if let Some(issue) = &tools.issue {
        issues.push(issue.clone());
    } else if cc.is_none() {
        issues.push(format!("{driver} په PATH کښې نشته. {}", repair()));
    }
    if native && issues.is_empty() {
        let reason = probe(&exe, tools.search_path())
            .unwrap_or(Some("لنډمهاله فولډر وګوره. Check the temporary folder."));
        linked = Some(reason.is_none());
        if let Some(reason) = reason {
            let advice = if tools.selection.starts_with("zig-") {
                "اصلي بنډل بيا نصب کړه. Restore the Complete kit and check the user cache."
            } else {
                repair()
            };
            issues.push(format!("پروګرام جوړ نه شو. {reason} {advice}"));
        }
    }
    let revision = tools.revision;
    let alternatives = candidates(&dirs, &exe, paths);
    let mut report = json!({"schema":1,"compiler":DISTRIBUTION,"revision":revision,"path":on_path,
        "candidates":alternatives, "runtime":runtime.is_some(),"driver":driver,"toolchain":tools.selection,"driver_found":cc.is_some(),"native_build":linked,
        "ok":issues.is_empty(),"issues":issues});
    if paths {
        report["paths"] = json!({"compiler":exe,"selected":selected,"runtime":runtime,"driver":cc});
    }
    if machine {
        println!("{report}");
    } else {
        println!(
            "ژبه · Jaba {DISTRIBUTION} · PATH {on_path} · {}",
            tools.selection
        );
        if let Some(rev) = revision {
            println!("Kit {}", &rev[..12]);
        }
        for item in alternatives.iter().filter(|v| v["status"] != "current") {
            println!(
                "PATH · {} · {}",
                item["status"].as_str().unwrap_or_default(),
                item["declared_version"].as_str().unwrap_or("unknown")
            );
            if let Some(path) = item["path"].as_str() {
                println!("  {path:?}");
            }
        }
        if on_path != "current" {
            println!(
                "د ژبې لار وګوره. Check the selected Jaba installation before using a bare command."
            );
        }
        if paths {
            println!("{}", report["paths"]);
        }
        if issues.is_empty() {
            println!("کتابتون او {driver} شته. Runtime and driver found.");
            if native {
                println!("پروګرام جوړ شو. Native build passed.");
            } else {
                println!("Check native linking with jaba halat --native");
            }
        }
        for issue in &issues {
            println!("غلطي — {issue}");
        }
    }
    Ok(i32::from(!issues.is_empty()))
}
