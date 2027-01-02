//! Local system operations. Paths are UTF-8 and process arguments are kept
//! separate all the way to the operating system.
use super::*;
use crate::standard::{Answer, BAD, RANGE, list, maybe, string};
use Data::{Array, Bool, Int, Text};
use jaba_catalog::Operation::{self, *};
use std::{
    env, fs,
    io::{self, Read, Seek},
    path::{Component, Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

pub(super) const LIMIT: usize = 16 * 1024 * 1024;
pub(super) fn texts(xs: &[Data]) -> Result<Vec<&str>, String> {
    xs.iter()
        .map(|x| {
            if let Text(s) = x {
                Ok(s.as_ref())
            } else {
                Err(BAD.into())
            }
        })
        .collect()
}
pub(super) fn duration(ms: i64) -> Result<Duration, String> {
    (1..=60000)
        .contains(&ms)
        .then(|| Duration::from_millis(ms as u64))
        .ok_or_else(|| RANGE.into())
}
pub(super) fn bounded(r: impl Read, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    r.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::Error::other(format!("له حد نه زيات — {limit}")));
    }
    Ok(bytes)
}
fn path_text(p: &Path) -> Answer {
    p.to_str().map(string).ok_or_else(|| "UTF-8".into())
}
fn normalize(p: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for part in p.components() {
        match part {
            Component::CurDir => (),
            Component::ParentDir if result.file_name().is_some() => {
                result.pop();
            }
            Component::ParentDir if result.has_root() && result.parent().is_none() => (),
            _ => result.push(part),
        }
    }
    if result.as_os_str().is_empty() {
        result.push(".")
    }
    result
}
// Keep the destination untouched until the new bytes are complete. A
// caller interrupting the write gets an error and drops the staged file.
fn replace_file(
    path: &Path,
    write: impl FnOnce(&mut fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let exists = match path.symlink_metadata() {
        Ok(m) if m.is_file() && !m.permissions().readonly() => true,
        Ok(_) => return Err(io::Error::other("د ليکلو وړ عادي فايل وټاکه")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(e) => return Err(e),
    };
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut stage = tempfile::NamedTempFile::new_in(parent)?;
    write(stage.as_file_mut())?;
    stage.as_file().sync_all()?;
    #[cfg(not(target_arch = "wasm32"))]
    if super::tasks::cancelled() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    if exists {
        stage.persist(path).map_err(|e| e.error)?;
    } else {
        stage.persist_noclobber(path).map_err(|e| e.error)?;
    }
    Ok(())
}

fn chunk(path: &Path, offset: i64, limit: i64) -> io::Result<Data> {
    if offset < 0 || !(4..=1_048_576).contains(&limit) || !path.is_file() {
        return Err(io::Error::other(RANGE));
    }
    let mut file = fs::File::open(path)?;
    let length = file.metadata()?.len();
    let start = offset as u64;
    if start > length {
        return Err(io::Error::other(RANGE));
    }
    file.seek(io::SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.take(limit as u64).read_to_end(&mut bytes)?;
    let more = bytes.len() == limit as usize && start + (bytes.len() as u64) < length;
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(e) if more && e.error_len().is_none() => {
            // Leave the partial scalar for the next read. A four-byte
            // minimum means a valid nonempty chunk always makes progress.
            std::str::from_utf8(&bytes[..e.valid_up_to()]).map_err(io::Error::other)?
        }
        Err(e) => return Err(io::Error::other(e)),
    };
    Ok(string(text))
}

fn files(op: Operation, p: &Path, tail: &[Data]) -> io::Result<Data> {
    match (op, tail) {
        (FileRead, []) => String::from_utf8(bounded(fs::File::open(p)?, LIMIT)?)
            .map(string)
            .map_err(io::Error::other),
        (FileChunk, [Int(start), Int(limit)]) => chunk(p, *start, *limit),
        (FileReplace, [Text(s)]) => {
            if s.len() > LIMIT {
                return Err(io::Error::other(RANGE));
            }
            replace_file(p, |file| file.write_all(s.as_bytes()))?;
            Ok(Int(s.len() as i64))
        }
        (FileWrite | FileAppend, [Text(s)]) => {
            if s.len() > LIMIT {
                return Err(io::Error::other(RANGE));
            }
            let mut f = fs::OpenOptions::new()
                .write(true)
                .create(true)
                .append(op == FileAppend)
                .truncate(op == FileWrite)
                .open(p)?;
            f.write_all(s.as_bytes())?;
            Ok(Int(s.len() as i64))
        }
        (FileSize, []) => i64::try_from(fs::metadata(p)?.len())
            .map(Int)
            .map_err(io::Error::other),
        (FileList, []) => {
            let mut names = Vec::new();
            for item in fs::read_dir(p)? {
                if names.len() >= 65536 {
                    return Err(io::Error::other(RANGE));
                }
                names.push(
                    item?
                        .file_name()
                        .into_string()
                        .map_err(|_| io::Error::other("UTF-8"))?,
                )
            }
            names.sort();
            Ok(list(names.into_iter().map(string)))
        }
        (FileTemp, []) => {
            let tmp = tempfile::NamedTempFile::new_in(p)?;
            let name = path_text(tmp.path()).map_err(io::Error::other)?;
            tmp.keep().map_err(|e| e.error)?;
            Ok(name)
        }
        (FileWatch, [Int(ms)]) => {
            let deadline = Instant::now() + duration(*ms).map_err(io::Error::other)?;
            let stamp = || fs::metadata(p).and_then(|m| Ok((m.len(), m.modified()?)));
            let initial = stamp()?;
            loop {
                if Instant::now() >= deadline {
                    return Ok(Bool(false));
                }
                std::thread::sleep((deadline - Instant::now()).min(Duration::from_millis(10)));
                match stamp() {
                    Ok(now) if now != initial => return Ok(Bool(true)),
                    Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Bool(true)),
                    Err(e) => return Err(e),
                    _ => (),
                }
            }
        }
        // create_dir_all treats the empty path as a successful no-op.
        (Directory, []) if p.as_os_str().is_empty() => Err(io::Error::other("د پوښۍ نوم وليکه")),
        (Directory, []) => fs::create_dir_all(p).map(|_| Bool(true)),
        (FileRemove, []) => fs::remove_file(p).map(|_| Bool(true)),
        (PathRoot, []) => {
            let path = p.canonicalize()?;
            path.ancestors()
                .find(|dir| dir.join("jaba.toml").is_file())
                .map(|dir| path_text(dir).map_err(io::Error::other))
                .unwrap_or_else(|| Err(io::Error::other("jaba.toml نشته")))
        }
        _ => Err(io::Error::other(BAD)),
    }
}
fn process(exe: &str, args: &[&str], input: &str, timeout: Duration) -> io::Result<Data> {
    if input.len() > LIMIT {
        return Err(io::Error::other(RANGE));
    }
    let mut stdin = tempfile::tempfile()?;
    stdin.write_all(input.as_bytes())?;
    stdin.rewind()?;
    let mut stdout = tempfile::tempfile()?;
    let mut stderr = tempfile::tempfile()?;
    let mut child = Command::new(exe)
        .args(args)
        .stdin(stdin)
        .stdout(stdout.try_clone()?)
        .stderr(stderr.try_clone()?)
        .spawn()?;
    let deadline = Instant::now() + timeout;
    let mut wait = || -> io::Result<_> {
        loop {
            if let Some(status) = child.try_wait()? {
                return Ok(status);
            }
            if Instant::now() >= deadline {
                return Err(io::Error::new(io::ErrorKind::TimedOut, "مهلت ختم شو"));
            }
            if stdout.metadata()?.len() > LIMIT as u64 || stderr.metadata()?.len() > LIMIT as u64 {
                return Err(io::Error::other(RANGE));
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let status = match wait() {
        Ok(status) => status,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
    };
    let status = match status.code() {
        Some(code) => code.to_string(),
        None => status.to_string(),
    };
    let capture = |file: &mut fs::File| -> io::Result<_> {
        file.rewind()?;
        String::from_utf8(bounded(file, LIMIT)?).map_err(io::Error::other)
    };
    Ok(list([
        string(status),
        string(capture(&mut stdout)?),
        string(capture(&mut stderr)?),
    ]))
}

fn distance(a: &str, b: &str) -> usize {
    let mut prev: Vec<_> = (0..=b.chars().take(128).count()).collect();
    for (i, c) in a.chars().take(128).enumerate() {
        let mut next = vec![i + 1];
        for (j, d) in b.chars().take(128).enumerate() {
            next.push(
                (prev[j] + usize::from(c != d))
                    .min(next[j] + 1)
                    .min(prev[j + 1] + 1),
            )
        }
        prev = next
    }
    *prev.last().unwrap()
}
fn flags(args: Vec<&str>, allowed: Vec<&str>) -> Answer {
    if allowed.len() > 256 {
        return Err(RANGE.into());
    }
    let mut positional = false;
    let mut values = vec![];
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        if !positional && arg == "--" {
            positional = true;
            continue;
        }
        if !positional && arg.starts_with('-') && arg != "-" {
            let (key, value) = arg
                .split_once('=')
                .map_or((arg, None), |(k, v)| (k, Some(v)));
            if allowed.contains(&key) {
                if value.is_some() {
                    return Err(format!("د {key} سره قيمت مه ليکه"));
                }
                values.push(string(key))
            } else if allowed.iter().any(|s| s.strip_suffix('=') == Some(key)) {
                let v = value
                    .or_else(|| it.next())
                    .ok_or_else(|| format!("د {key} قيمت وليکه"))?;
                values.push(string(format!("{key}={v}")))
            } else {
                let hint = allowed
                    .iter()
                    .min_by_key(|s| distance(key, s))
                    .map(|s| format!(" — {s} وکاروه"))
                    .unwrap_or_default();
                return Err(format!("ناسم اختيار «{key}»{hint}"));
            }
        } else {
            values.push(string(arg))
        }
    }
    Ok(list(values))
}
pub(super) fn execute(op: Operation, args: &[Data]) -> Answer {
    match (op, args) {
        (
            FileRead | FileWrite | FileAppend | FileSize | FileList | FileTemp | FileWatch
            | Directory | FileRemove | PathRoot | FileReplace | FileChunk,
            [Text(s), rest @ ..],
        ) => files(op, Path::new(s.as_ref()), rest).map_err(|e| format!("«{s}» — {e}")),
        (PathChild, [Text(base), Text(leaf)]) => {
            if leaf.is_empty()
                || leaf.ends_with([' ', '.'])
                || leaf.contains(['/', '\\', ':'])
                || leaf.chars().any(char::is_control)
            {
                return Err("د فايل يو نوم ورکړه".into());
            }
            path_text(&Path::new(base.as_ref()).join(leaf.as_ref()))
        }
        (PathJoin, [Text(a), Text(b)]) => path_text(&Path::new(a.as_ref()).join(b.as_ref())),
        (PathParts, [Text(s)]) => {
            let p = Path::new(s.as_ref());
            Ok(list([
                string(p.parent().and_then(Path::to_str).unwrap_or_default()),
                string(p.file_name().and_then(|s| s.to_str()).unwrap_or_default()),
            ]))
        }
        (PathExt, [Text(s)]) => Ok(string(
            Path::new(s.as_ref())
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or_default(),
        )),
        (PathNormal, [Text(s)]) => path_text(&normalize(Path::new(s.as_ref()))),
        (Platform, []) => Ok(string(format!("{}-{}", env::consts::OS, env::consts::ARCH))),
        (Env, [Text(name)]) => {
            if name.contains(['\0', '=']) || name.is_empty() {
                return Err("ناسم نوم".into());
            }
            Ok(maybe(
                env::var_os(name.as_ref())
                    .map(|s| s.into_string().map(string).map_err(|_| "UTF-8"))
                    .transpose()?,
            ))
        }
        (Args, []) => Ok(list(
            env::args_os()
                .skip(1)
                .map(|s| s.into_string().map(string).map_err(|_| "UTF-8"))
                .collect::<Result<Vec<_>, _>>()?,
        )),
        (Process, [Text(exe), Array(xs), Text(input), Int(ms)]) => {
            process(exe, &texts(xs)?, input, duration(*ms)?).map_err(|e| format!("{exe} — {e}"))
        }
        (Exit, _) => Err(RANGE.into()),
        (Prompt, [Text(prompt)]) => {
            let mut out = io::stdout().lock();
            out.write_all(prompt.as_bytes())
                .and_then(|_| out.flush())
                .map_err(|e| e.to_string())?;
            crate::input::line(io::stdin().lock())
        }
        (Stderr, [Text(s)]) => writeln!(io::stderr().lock(), "{s}")
            .map(|_| Bool(true))
            .map_err(|e| e.to_string()),
        (Setting, [Text(s), Text(path)]) => {
            if s.len() > LIMIT {
                return Err(RANGE.into());
            }
            let root = s.parse::<toml::Value>().map_err(|e| e.to_string())?;
            let v = path
                .split('.')
                .try_fold(&root, |v, key| v.get(key))
                .ok_or_else(|| format!("«{path}» نشته"))?;
            Ok(string(if let Some(text) = v.as_str() {
                text.to_string()
            } else {
                v.to_string()
            }))
        }
        (Flags, [Array(args), Array(allowed)]) => flags(texts(args)?, texts(allowed)?),
        (Help, [Text(name), Array(xs)]) => Ok(string(format!(
            "{name} — اختيارونه {}",
            texts(xs)?.join(" ")
        ))),
        _ => Err(BAD.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupted_replacement_preserves_original() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("زما ټولګی.txt");
        replace_file(&path, |file| file.write_all(b"original"))?;
        let result = replace_file(&path, |file| {
            file.write_all(b"partial")?;
            Err(io::ErrorKind::Interrupted.into())
        });
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Interrupted);
        assert_eq!(fs::read(&path)?, b"original");
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        replace_file(&path, |file| file.write_all("پښتو ۰1".as_bytes()))?;
        assert_eq!(fs::read_to_string(&path)?, "پښتو ۰1");
        Ok(())
    }

    #[test]
    fn concurrent_creation_is_not_overwritten() -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("new");
        let result = replace_file(&path, |file| {
            fs::write(&path, b"other")?;
            file.write_all(b"staged")
        });
        assert!(result.is_err());
        assert_eq!(fs::read(&path)?, b"other");
        assert_eq!(fs::read_dir(dir.path())?.count(), 1);
        Ok(())
    }
}
