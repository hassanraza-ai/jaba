//! Resolve native inputs once per build. No project configuration selects a driver.
use super::*;
use std::env;

#[cfg(feature = "public-beta")]
pub const DISTRIBUTION: &str = "0.12.0-beta.2";
#[cfg(not(feature = "public-beta"))]
pub const DISTRIBUTION: &str = env!("CARGO_PKG_VERSION");

const COMPLETE: &str = "zig-0.14.1-x86_64-linux-gnu.2.39";
const REPAIR: &str = "بنډل سم نه دے. اصلي بنډل بيا نصب کړه. Restore the matching compiler, runtime and tools from the same kit.";

pub struct NativeInputs {
    pub runtime: Option<PathBuf>,
    pub driver: Option<PathBuf>,
    pub selection: &'static str,
    pub revision: Option<String>,
    pub issue: Option<String>,
    search: Vec<PathBuf>,
}

pub fn executable(path: &Path) -> bool {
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

fn search_path() -> Vec<PathBuf> {
    let cwd = env::current_dir().and_then(fs::canonicalize).ok();
    env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .filter(|p| {
            let Ok(real) = p.canonicalize() else {
                return false;
            };
            !cwd.as_ref()
                .is_some_and(|d| d.parent().is_some() && real.starts_with(d))
                && !real.ancestors().any(|d| d.join("jaba.toml").is_file())
        })
        .collect()
}

fn check(root: &Path, files: &serde_json::Value, key: &str) -> io::Result<()> {
    let path = root.join(key);
    if !path.symlink_metadata()?.is_file() || files[key] != digest(&path)? {
        return Err(io::Error::other(REPAIR));
    }
    Ok(())
}

impl NativeInputs {
    pub fn search_path(&self) -> &[PathBuf] {
        &self.search
    }
    pub(super) fn bundled(&self) -> bool {
        self.selection == COMPLETE
    }
    pub fn name(&self) -> &'static str {
        match self.selection {
            COMPLETE => "zig cc",
            "explicit" => "JABA_CC",
            _ => link::CC,
        }
    }

    fn kit(&mut self, root: &Path, exe: &Path) -> io::Result<()> {
        let path = root.join("jaba-kit.json");
        if !path.try_exists()? && !root.join("toolchain").try_exists()? {
            return Ok(());
        }
        let meta = path.symlink_metadata()?;
        if !meta.is_file() || meta.len() > 8 * 1024 * 1024 {
            return Err(io::Error::other(REPAIR));
        }
        let m: serde_json::Value = serde_json::from_reader(fs::File::open(path)?)?;
        let rev = m["revision"].as_str().unwrap_or_default();
        let archive = root.join("lib").join(link::RUNTIME);
        if m["schema"] != 1
            || m["compiler"] != DISTRIBUTION
            || m["server"] != DISTRIBUTION
            || m["host"] != format!("{}-{}", env::consts::OS, env::consts::ARCH)
            || rev.len() != 40
            || !rev.bytes().all(|b| b.is_ascii_hexdigit())
            || root.join("lib").is_symlink()
            || self.runtime.as_ref() != Some(&archive)
        {
            return Err(io::Error::other(REPAIR));
        }
        let files = &m["files"];
        check(
            root,
            files,
            &format!("bin/{}", exe.file_name().unwrap().to_string_lossy()),
        )?;
        check(root, files, &format!("lib/{}", link::RUNTIME))?;
        if m.get("toolchain").is_some() || root.join("toolchain").try_exists()? {
            if !cfg!(all(target_os = "linux", target_arch = "x86_64")) || m["toolchain"] != COMPLETE
            {
                return Err(io::Error::other(REPAIR));
            }
            self.selection = COMPLETE;
            self.driver = None;
            // Never treat manifest entries as command names or filesystem paths.
            let mut pending = vec![root.join("toolchain")];
            let mut count = 0;
            while let Some(dir) = pending.pop() {
                if !dir.symlink_metadata()?.is_dir() {
                    return Err(io::Error::other(REPAIR));
                }
                for item in fs::read_dir(dir)? {
                    let item = item?;
                    let path = item.path();
                    if item.file_type()?.is_dir() {
                        pending.push(path);
                        continue;
                    }
                    let key = path.strip_prefix(root).unwrap().to_string_lossy();
                    check(root, files, &key)?;
                    count += 1;
                }
            }
            let driver = root.join("toolchain/zig");
            if !executable(&driver)
                || !root.join("toolchain/lib/std/std.zig").is_file()
                || count
                    != files
                        .as_object()
                        .unwrap()
                        .keys()
                        .filter(|k| k.starts_with("toolchain/"))
                        .count()
            {
                return Err(io::Error::other(REPAIR));
            }
            self.driver = Some(driver);
        }
        self.revision = Some(rev.to_owned());
        Ok(())
    }

    pub(super) fn command(&self) -> io::Result<Command> {
        if let Some(issue) = &self.issue {
            return Err(io::Error::other(issue.clone()));
        }
        let path = self.driver.as_ref().ok_or_else(|| {
            io::Error::other(format!("{} نشته. jaba halat --native", self.name()))
        })?;
        let mut cmd = Command::new(path);
        cmd.env(
            "PATH",
            env::join_paths(&self.search).map_err(io::Error::other)?,
        );
        if self.bundled() {
            for key in [
                "ZIG_LIB_DIR",
                "ZIG_GLOBAL_CACHE_DIR",
                "ZIG_LOCAL_CACHE_DIR",
                "CPATH",
                "C_INCLUDE_PATH",
                "LIBRARY_PATH",
                "COMPILER_PATH",
                "CCC_OVERRIDE_OPTIONS",
            ] {
                cmd.env_remove(key);
            }
            cmd.args(["cc", "-target", "x86_64-linux-gnu.2.39", "-lunwind"]);
        }
        Ok(cmd)
    }
}

pub fn native_inputs() -> io::Result<NativeInputs> {
    let exe = env::current_exe()?.canonicalize()?;
    let dir = exe.parent().unwrap();
    let root = dir.parent().filter(|_| dir.ends_with("bin"));
    let runtime = [
        dir.join(link::RUNTIME),
        root.unwrap_or(dir).join("lib").join(link::RUNTIME),
    ]
    .into_iter()
    .find(|p| p.is_file());
    let search = search_path();
    let explicit = env::var_os("JABA_CC").map(PathBuf::from);
    let (selection, driver) = if let Some(path) = explicit {
        (
            "explicit",
            (path.is_absolute() && executable(&path)).then_some(path),
        )
    } else {
        let name = format!("{}{}", link::CC, env::consts::EXE_SUFFIX);
        (
            "host",
            search
                .iter()
                .map(|dir| dir.join(&name))
                .find(|p| executable(p)),
        )
    };
    let mut inputs = NativeInputs {
        driver,
        runtime,
        selection,
        revision: None,
        issue: None,
        search,
    };
    if let Some(root) = root
        && inputs.kit(root, &exe).is_err()
    {
        inputs.issue = Some(REPAIR.to_owned());
    }
    if inputs.runtime.is_none() {
        inputs.issue = Some(format!(
            "کتابتون نشته. {} نشته. Restore the matching runtime in the kit's lib folder.",
            link::RUNTIME
        ));
    } else if inputs.selection == "explicit" && inputs.driver.is_none() && inputs.issue.is_none() {
        inputs.issue = Some(
            "د کمپایلر پوره لار وليکه. Set JABA_CC to an absolute executable path or unset it."
                .to_owned(),
        );
    }
    Ok(inputs)
}
