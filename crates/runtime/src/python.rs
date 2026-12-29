//! One isolated interpreter per call. Anonymous files avoid pipe deadlocks
//! and allow the parent to enforce a deadline even on a stalled module.
use super::*;
use std::{
    io::{self, Read, Seek},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
const LIMIT: usize = 16 * 1024 * 1024;
fn bad() -> io::Error {
    io::Error::other("د Python ځواب ناسم دے")
}

fn encode(args: &[V]) -> io::Result<Vec<u8>> {
    let mut bytes = vec![];
    for &v in args {
        let data = read(v).ok_or_else(bad)?;
        let size = match &data {
            Data::Text(s) => 8 + s.len(),
            Data::Array(a) => 8 + a.len() * 8,
            _ => 8,
        };
        if bytes.len() + size + 1 > LIMIT {
            return Err(io::Error::other("Python 16 MiB"));
        }
        bytes.push(v.tag as u8);
        match data {
            Data::Text(s) => {
                bytes.extend((s.len() as u64).to_le_bytes());
                bytes.extend(s.as_bytes())
            }
            Data::Array(xs) => {
                bytes.extend((xs.len() as u64).to_le_bytes());
                for x in xs.iter() {
                    let Data::Int(n) = x else { return Err(bad()) };
                    bytes.extend(n.to_le_bytes())
                }
            }
            Data::Int(_) | Data::Decimal(_) | Data::Bool(_) => bytes.extend(v.n.to_le_bytes()),
            _ => return Err(bad()),
        }
    }
    Ok(bytes)
}

fn decode(bytes: &[u8], tag: i64) -> io::Result<Data> {
    let Some((&status, body)) = bytes.split_first() else {
        return Err(bad());
    };
    if body.len() > LIMIT {
        return Err(bad());
    }
    if status != 0 {
        return Err(io::Error::other(String::from_utf8_lossy(body).into_owned()));
    }
    let number = |s: &[u8]| s.try_into().map(i64::from_le_bytes).map_err(|_| bad());
    Ok(match tag {
        1 => Data::Int(number(body)?),
        2 if matches!(number(body)?, 0 | 1) => Data::Bool(number(body)? != 0),
        8 => Data::Decimal(number(body)?),
        4 => Data::Text(std::str::from_utf8(body).map_err(|_| bad())?.into()),
        5 if body.len() % 8 == 0 => Data::Array(Rc::new(
            body.chunks_exact(8)
                .map(|s| number(s).map(Data::Int))
                .collect::<io::Result<_>>()?,
        )),
        _ => return Err(bad()),
    })
}
pub(super) fn run(
    exe: &str,
    timeout_ms: u32,
    path: &str,
    symbol: &str,
    args: &[V],
    tag: i64,
) -> io::Result<Data> {
    let mut input = tempfile::tempfile()?;
    input.write_all(&encode(args)?)?;
    input.rewind()?;
    let mut output = tempfile::tempfile()?;
    let mut worker = Command::new(exe)
        .args([
            "-I",
            "-B",
            "-c",
            concat!(include_str!("values.py"), "\n", include_str!("worker.py")),
            path,
            symbol,
            &tag.to_string(),
        ])
        .stdin(input)
        .stdout(output.try_clone()?)
        .stderr(Stdio::null())
        .spawn()?;
    let deadline = Instant::now() + Duration::from_millis(timeout_ms.into());
    loop {
        match worker.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(status)) => return Err(io::Error::other(format!("Python — {status}"))),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(2)),
            result => {
                let _ = worker.kill();
                let _ = worker.wait();
                result?;
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    format!("Python timeout {timeout_ms} ms"),
                ));
            }
        }
    }
    output.rewind()?;
    let mut bytes = vec![];
    output.take((LIMIT + 2) as u64).read_to_end(&mut bytes)?;
    decode(&bytes, tag)
}
