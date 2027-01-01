//! Inspect this installation without loading the current project or starting an editor.
use crate::DISTRIBUTION;
use serde_json::{Value, json};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub(super) fn executable(path: &Path) -> bool {
    let Ok(meta) = path.metadata() else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o111 == 0 {
            return false;
        }
    }
    meta.is_file()
}

fn find(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    let file = format!("{name}{}", env::consts::EXE_SUFFIX);
    dirs.iter().map(|d| d.join(&file)).find(|p| executable(p))
}

fn verify(exe: &Path, archive: &Path) -> io::Result<Option<String>> {
    let bin = exe.parent().ok_or_else(|| io::Error::other("bin"))?;
    let Some(root) = bin.parent().filter(|_| bin.ends_with("bin")) else {
        return Ok(None);
    };
    let manifest = root.join("jaba-kit.json");
    if !manifest.try_exists()? {
        return Ok(None);
    }
    let m: Value = serde_json::from_reader(fs::File::open(manifest)?)?;
    let rev = m["revision"].as_str().unwrap_or_default();
    if m["schema"] != 1
        || m["compiler"] != DISTRIBUTION
        || m["server"] != DISTRIBUTION
        || m["host"] != format!("{}-{}", env::consts::OS, env::consts::ARCH)
        || rev.len() != 40
        || !rev.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(io::Error::other("kit"));
    }
    for (folder, p) in [("bin", exe), ("lib", archive)] {
        let file = p
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| io::Error::other("file"))?;
        let key = format!("{folder}/{file}");
        let expected = root.join(&key);
        if !expected.symlink_metadata()?.is_file()
            || expected.canonicalize()? != p.canonicalize()?
            || m["files"][&key] != jaba_codegen::digest(p)?
        {
            return Err(io::Error::other("digest"));
        }
    }
    Ok(Some(rev.to_owned()))
}

fn probe(exe: &Path, dirs: &[PathBuf]) -> io::Result<bool> {
    let tmp = tempfile::tempdir()?;
    fs::write(tmp.path().join("hello.jaba"), "وليکه(\"سلام دنيا\")\n")?;
    let status = Command::new(exe)
        .args(["jor", "kra", "hello.jaba", "-o", "hello"])
        .env("PATH", env::join_paths(dirs).map_err(io::Error::other)?)
        .current_dir(tmp.path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    Ok(status.success()
        && tmp
            .path()
            .join(format!("hello{}", env::consts::EXE_SUFFIX))
            .is_file())
}

fn repair() -> &'static str {
    if cfg!(windows) {
        "Install Clang, Visual Studio C++ tools and Windows SDK. Open an x64 developer shell."
    } else if cfg!(target_os = "macos") {
        "Install Xcode Command Line Tools with xcode-select --install."
    } else {
        "Ubuntu 24.04: sudo apt install clang-18 build-essential"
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
    let (driver, archive) = jaba_codegen::native_inputs();
    let runtime = archive.ok();
    let selected = find(&dirs, "jaba").and_then(|p| p.canonicalize().ok());
    let on_path = match &selected {
        None => "missing",
        Some(p) if p == &exe => "current",
        Some(_) => "different",
    };
    let cc = find(&dirs, driver);
    let inventory = runtime.as_deref().map(|p| verify(&exe, p)).transpose();
    let mut linked = None;
    let mut issues = Vec::new();
    if runtime.is_none() {
        issues
            .push("کتابتون نشته. Restore the matching runtime in the kit's lib folder.".to_owned());
    } else if inventory.is_err() {
        issues.push(
            "بنډل سم نه دے. Restore the original compiler and runtime from the same kit."
                .to_owned(),
        );
    }
    if cc.is_none() {
        issues.push(format!("{driver} نشته. {}", repair()));
    }
    if native && issues.is_empty() {
        let ok = probe(&exe, &dirs).unwrap_or(false);
        linked = Some(ok);
        if !ok {
            issues.push(format!(
                "پروګرام جوړ نه شو. Check the temporary folder and linker. {}",
                repair()
            ));
        }
    }
    let revision = inventory.ok().flatten().flatten();
    let mut report = json!({"schema":1,"compiler":DISTRIBUTION,"revision":revision,"path":on_path,
        "runtime":runtime.is_some(),"driver":driver,"driver_found":cc.is_some(),"native_build":linked,
        "ok":issues.is_empty(),"issues":issues});
    if paths {
        report["paths"] = json!({"compiler":exe,"selected":selected,"runtime":runtime,"driver":cc});
    }
    if machine {
        println!("{report}");
    } else {
        println!("ژبه · Jaba {DISTRIBUTION} · PATH {on_path}");
        if let Some(rev) = revision {
            println!("Kit {}", &rev[..12]);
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
