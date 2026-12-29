use super::*;
use crate::{
    standard::{Answer, BAD, RANGE, list, string},
    systems::{LIMIT, bounded},
};
use Data::{Array, Bool, Int, Text};
use base64::{Engine, engine::general_purpose::STANDARD};
use jaba_catalog::Operation::{self, *};
use std::{
    io::{self, Read},
    path::Component,
};
const MAX: usize = LIMIT / 8;
pub(super) fn bytes(xs: &[Data]) -> Result<Vec<u8>, String> {
    if xs.len() > MAX {
        return Err(RANGE.into());
    }
    xs.iter()
        .enumerate()
        .map(|(i, x)| match x {
            Int(v @ 0..=255) => Ok(*v as u8),
            _ => Err(format!("ناسم بايټ {i}")),
        })
        .collect()
}
pub(super) fn array(xs: Vec<u8>) -> Answer {
    if xs.len() > MAX {
        return Err(RANGE.into());
    }
    Ok(list(xs.into_iter().map(|x| Int(x.into()))))
}
fn width(w: i64) -> Result<usize, String> {
    if matches!(w, 1 | 2 | 4 | 8) {
        Ok(w as usize)
    } else {
        Err(RANGE.into())
    }
}
fn cap(n: i64) -> Result<usize, String> {
    if (0..=MAX as i64).contains(&n) {
        Ok(n as usize)
    } else {
        Err(RANGE.into())
    }
}
fn archive(path: &str, name: Option<&str>, limit: usize) -> io::Result<Data> {
    // Return a copy in memory. Never materialize paths or follow archive links.
    let mut tar = tar::Archive::new(std::fs::File::open(path)?.take(LIMIT as u64 + 1));
    let mut names = vec![];
    for (i, item) in tar.entries()?.enumerate() {
        let mut entry = item?;
        if i >= 65536 || name.is_none() && i >= limit {
            return Err(io::Error::other(RANGE));
        }
        let path = entry.path()?;
        if path
            .components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
            || !entry.header().entry_type().is_file()
        {
            return Err(io::Error::other("TAR — ناسمه لار يا قسم"));
        }
        let file = path.to_str().ok_or_else(|| io::Error::other("UTF-8"))?;
        if Some(file) == name {
            if entry.size() > limit as u64 {
                return Err(io::Error::other(RANGE));
            }
            return array(bounded(&mut entry, limit)?).map_err(io::Error::other);
        }
        if name.is_none() {
            names.push(string(file))
        }
    }
    if name.is_some() {
        return Err(io::Error::other("TAR — فايل نشته"));
    }
    Ok(list(names))
}
pub(super) fn execute(op: Operation, args: &[Data]) -> Answer {
    match (op, args) {
        (WriteInt, [Int(value), Int(w), Bool(big)]) => {
            let n = width(*w)?;
            let shift = (8 - n) * 8;
            if (*value << shift) >> shift != *value {
                return Err(RANGE.into());
            }
            let mut out = value.to_le_bytes()[..n].to_vec();
            if *big {
                out.reverse()
            }
            array(out)
        }
        (ReadInt, [Array(xs), Int(start), Int(w), Bool(big)]) => {
            let n = width(*w)?;
            let offset = usize::try_from(*start).map_err(|_| RANGE)?;
            let part = xs
                .get(offset..)
                .and_then(|s| s.get(..n))
                .ok_or_else(|| format!("لنډ بايټ {}", offset.max(xs.len())))?;
            let mut raw = bytes(part)?;
            if *big {
                raw.reverse()
            }
            let mut padded = [if raw[n - 1] & 128 == 0 { 0 } else { 255 }; 8];
            padded[..n].copy_from_slice(&raw);
            Ok(Int(i64::from_le_bytes(padded)))
        }
        (Hex, [Array(xs)]) => Ok(string(
            bytes(xs)?
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
        )),
        (Unhex, [Text(s)]) => {
            if s.len() > MAX * 2 || s.len() % 2 != 0 || !s.is_ascii() {
                return Err(RANGE.into());
            }
            array(
                (0..s.len())
                    .step_by(2)
                    .map(|i| {
                        u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| format!("ناسم بايټ {i}"))
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            )
        }
        (B64, [Array(xs)]) => Ok(string(STANDARD.encode(bytes(xs)?))),
        (Un64, [Text(s)]) if s.len() <= MAX * 2 => {
            array(STANDARD.decode(s.as_bytes()).map_err(|e| e.to_string())?)
        }
        (Compress, [Array(xs)]) => {
            let input = bytes(xs)?;
            let gzip =
                flate2::read::GzEncoder::new(input.as_slice(), flate2::Compression::default());
            array(bounded(gzip, MAX).map_err(|e| e.to_string())?)
        }
        (Decompress, [Array(xs), Int(n)]) => {
            let input = bytes(xs)?;
            let gzip = flate2::read::MultiGzDecoder::new(input.as_slice());
            array(bounded(gzip, cap(*n)?).map_err(|e| e.to_string())?)
        }
        (TarList, [Text(p), Int(n)]) => {
            archive(p, None, cap(*n)?).map_err(|e| format!("{p} — {e}"))
        }
        (TarRead, [Text(p), Text(name), Int(n)]) => {
            archive(p, Some(name), cap(*n)?).map_err(|e| format!("{p} — {e}"))
        }
        _ => Err(BAD.into()),
    }
}
