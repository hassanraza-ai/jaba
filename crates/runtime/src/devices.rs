//! Interactive backends are optional. Launch a bounded helper only for
//! explicit device operations. Data crosses the boundary as UTF-8 JSON.
use super::*;
use crate::standard::{Answer, BAD, RANGE, list, string};
use Data::{Array, Int, Text};
use jaba_catalog::Operation::{self, *};
use serde_json::{Value, json};
use std::{
    io::{Read, Seek},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

fn invoke(request: Value, limit: u64) -> Result<Value, String> {
    let error = |e: std::io::Error| format!("Python 3 — {e}");
    let mut input = tempfile::tempfile().map_err(error)?;
    serde_json::to_writer(&mut input, &request).map_err(|e| e.to_string())?;
    input.rewind().map_err(error)?;
    let mut output = tempfile::tempfile().map_err(error)?;
    let mut child = Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args(["-I", "-B", "-c", include_str!("devices.py")])
        .stdin(input)
        .stdout(output.try_clone().map_err(error)?)
        .stderr(Stdio::null())
        .spawn()
        .map_err(error)?;
    let deadline = Instant::now() + Duration::from_millis(limit + 5000);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break,
            Ok(Some(status)) => return Err(format!("وسيله — {status}")),
            Ok(None) if Instant::now() < deadline && !tasks::cancelled() => {
                std::thread::sleep(Duration::from_millis(10))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("د وسيلې وخت ختم شو".into());
            }
        }
    }
    output.rewind().map_err(error)?;
    let reply: Value =
        serde_json::from_reader(output.take(16 * 1024 * 1024)).map_err(|e| e.to_string())?;
    if let Some(reason) = reply["error"].as_str() {
        return Err(reason.into());
    }
    Ok(reply)
}
pub(super) fn execute(op: Operation, args: &[Data]) -> Answer {
    match (op, args) {
        (Play, [Array(samples), Int(rate @ 8000..=192000)])
            if (1..=1_000_000).contains(&samples.len()) =>
        {
            let pcm = samples
                .iter()
                .map(|x| match x {
                    Int(n) => i16::try_from(*n).ok(),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()
                .ok_or(RANGE)?;
            let duration = 1000 * pcm.len() as u64 / *rate as u64;
            let reply = invoke(json!(["play", rate, pcm]), duration)?;
            Ok(Int(reply.as_i64().ok_or(BAD)?))
        }
        (RecordSound, [Int(count @ 1..=1_000_000), Int(rate @ 8000..=192000)])
            if *count <= 60 * rate =>
        {
            let reply = invoke(
                json!(["record", rate, count]),
                1000 * *count as u64 / *rate as u64,
            )?;
            let samples = reply.as_array().ok_or(BAD)?;
            if samples.len() != *count as usize {
                return Err(BAD.into());
            }
            Ok(Array(Rc::new(
                samples
                    .iter()
                    .map(|x| x.as_i64().map(Int))
                    .collect::<Option<_>>()
                    .ok_or(BAD)?,
            )))
        }
        (
            Form | Events,
            [
                Text(title),
                Text(label),
                Array(items),
                Int(ms @ 100..=300000),
            ],
        ) if title.len() <= 256 && label.len() <= 512 && items.len() <= 256 => {
            let options = items
                .iter()
                .map(|x| match x {
                    Text(s) if s.len() <= 512 => Some(s.as_ref()),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()
                .ok_or(RANGE)?;
            let reply = invoke(
                json!(["form", title.as_ref(), label.as_ref(), options, ms]),
                *ms as u64,
            )?;
            if op == Events {
                return Ok(list(
                    reply["events"]
                        .as_array()
                        .ok_or(BAD)?
                        .iter()
                        .filter_map(Value::as_str)
                        .map(string),
                ));
            }
            reply["value"]
                .as_str()
                .map(string)
                .ok_or_else(|| "کړکۍ بنده شوه".into())
        }
        _ => Err(RANGE.into()),
    }
}
