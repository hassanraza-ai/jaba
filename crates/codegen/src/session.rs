//! Single-process prototype. Never accept a cache entry from a project file.
//! The normal ownership stamp protects existing output on every rebuild.
use super::*;

#[derive(Default)]
pub struct BuildSession {
    last: Option<(Inputs, String)>,
}

#[derive(PartialEq)]
struct Inputs {
    executable: PathBuf,
    compiler: String,
    runtime: String,
    driver: Vec<u8>,
    driver_path: PathBuf,
    target: &'static str,
    release: bool,
    c_source: String,
}

fn artifact(path: &Path) -> io::Result<String> {
    let stamp = path.with_file_name(format!(
        ".{}.jaba-build",
        path.file_name()
            .ok_or_else(|| io::Error::other("ناسم نوم"))?
            .to_string_lossy()
    ));
    if !path.symlink_metadata()?.is_file()
        || !stamp.symlink_metadata()?.is_file()
        || stamp.metadata()?.len() != 64
    {
        return Err(io::Error::other("ناسم بنډل"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path.metadata()?.permissions().mode() & 0o111 == 0 {
            return Err(io::Error::other("اجازه نشته"));
        }
    }
    let contents = digest(path)?;
    if fs::read_to_string(stamp)? != contents {
        return Err(io::Error::other("ناسم بنډل"));
    }
    Ok(contents)
}

impl BuildSession {
    /// Return true only when this process already built the same executable
    /// from the same inputs and its contents still match. Never execute it.
    pub fn build(&mut self, source: &str, out: &Path, release: bool) -> io::Result<bool> {
        let previous = self.last.take();
        let tools = native_inputs()?;
        let driver = tools.command()?.arg("--version").output()?;
        if !driver.status.success() {
            return Err(io::Error::other("Clang نشته"));
        }
        let inputs = Inputs {
            executable: executable(out),
            compiler: digest(&std::env::current_exe()?)?,
            runtime: digest(tools.runtime.as_ref().unwrap())?,
            driver_path: tools.driver.unwrap(),
            driver: driver.stdout,
            target: std::env::consts::ARCH,
            release,
            c_source: format!("{:x}", Sha256::digest(source.as_bytes())),
        };
        if let Some((prior, hash)) = previous
            && prior == inputs
            && artifact(&inputs.executable).is_ok_and(|now| now == hash)
        {
            self.last = Some((inputs, hash));
            return Ok(true);
        }
        build(source, out, release)?;
        let hash = artifact(&inputs.executable)?;
        self.last = Some((inputs, hash));
        Ok(false)
    }
}
