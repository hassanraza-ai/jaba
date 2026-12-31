//! Test fixtures and structured diagnostics are local to the current thread.
use super::*;
use crate::standard::{Answer, BAD, RANGE, dispatch, string};
use Data::{Array, Bool, Int, Text};
use jaba_catalog::Operation::{self, *};
use std::{
    cell::Cell,
    time::{SystemTime, UNIX_EPOCH},
};

#[cfg(not(target_arch = "wasm32"))]
use std::ffi::{CStr, c_char};

thread_local! {
    static FIXED:Cell<Option<i64>>=const{Cell::new(None)};
    static DIRS:RefCell<Vec<tempfile::TempDir>>=const{RefCell::new(Vec::new())};
}
pub(super) fn now() -> i64 {
    FIXED.get().unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64
    })
}
fn compare(expected: &Data, actual: &Data) -> Answer {
    if expected == actual {
        Ok(Bool(true))
    } else {
        Err(format!(
            "تمه «{}» وه، ترلاسه «{}» شول",
            expected.render(),
            actual.render()
        ))
    }
}
fn execute(site: &str, op: Operation, args: &[Data]) -> Answer {
    match (op, args) {
        (AssertText | AssertNum, [expected, actual]) => compare(expected, actual),
        (AssertRows, [Array(expected), Array(actual)]) => {
            if expected.len() != actual.len() {
                return compare(&Int(expected.len() as i64), &Int(actual.len() as i64))
                    .map_err(|e| format!("اوږدوالے — {e}"));
            }
            for (i, (x, y)) in expected.iter().zip(actual.iter()).enumerate() {
                compare(x, y).map_err(|e| format!("قطار {} — {e}", i + 1))?;
            }
            Ok(Bool(true))
        }
        (AssertError, [Text(expected), Text(actual)]) => {
            if !expected.is_empty() && actual.contains(expected.as_ref()) {
                Ok(Bool(true))
            } else {
                Err(format!("غلطي «{expected}» نشته — {actual}"))
            }
        }
        (Freeze, [Int(epoch)]) => {
            FIXED.set(Some(*epoch));
            Ok(Int(*epoch))
        }
        (Tick, [Int(n)]) => {
            if *n < 0 {
                return Err(RANGE.into());
            }
            let epoch = FIXED
                .get()
                .ok_or("ساعت وټاکه")?
                .checked_add(*n)
                .ok_or(RANGE)?;
            FIXED.set(Some(epoch));
            Ok(Int(epoch))
        }
        (Restore, []) => {
            FIXED.set(None);
            Ok(Int(now()))
        }
        (TempDir, []) => DIRS.with_borrow_mut(|dirs| {
            if dirs.len() >= 128 {
                return Err(RANGE.into());
            }
            let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
            let name = string(dir.path().to_str().ok_or("UTF-8")?);
            dirs.push(dir);
            Ok(name)
        }),
        (EndTemp, [Text(path)]) => DIRS.with_borrow_mut(|dirs| {
            let i = dirs
                .iter()
                .position(|d| d.path().to_str() == Some(path.as_ref()))
                .ok_or("د ازموينې پوښۍ نشته")?;
            dirs.swap_remove(i).close().map_err(|e| e.to_string())?;
            Ok(Bool(true))
        }),
        (Context, [Text(task), Text(reason)]) => Ok(string(format!("{site} {task} — {reason}"))),
        (
            Event,
            [
                Int(level @ 0..=3),
                Int(minimum @ 0..=3),
                Text(message),
                Bool(json),
            ],
        ) => {
            if level < minimum {
                return Ok(Bool(false));
            }
            let level = ["تفصيل", "خبر", "پام", "غلطي"][*level as usize];
            let time = now();
            let line = if *json {
                serde_json::json!({"level":level,"message":message.as_ref(),"source":site,"time":time}).to_string()
            } else {
                format!("{time} {level} — {site} — {message}")
            };
            writeln!(std::io::stderr().lock(), "{line}").map_err(|e| e.to_string())?;
            Ok(Bool(true))
        }
        (Event, _) => Err(RANGE.into()),
        _ => Err(BAD.into()),
    }
}
/// # Safety
/// The generated site pointer must reference a terminated source location
/// for the duration of this synchronous call.
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jb_quality(site: *const c_char, id: V, a: V, b: V, c: V, d: V) -> V {
    // SAFETY: emitted as a NUL-terminated byte literal by the compiler.
    let site = unsafe { CStr::from_ptr(site) }.to_string_lossy();
    dispatch_at(&site, id, [a, b, c, d])
}
pub(super) fn dispatch_at(site: &str, id: V, inputs: [V; 4]) -> V {
    dispatch(id, inputs, |op, args| {
        execute(site, op, args).map_err(|e| format!("{site} — {e}"))
    })
}
