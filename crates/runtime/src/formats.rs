//! Tabular rows cross module boundaries as individual JSON documents.
//! A zero-row result remains distinct from a failed parse.
use super::*;
use crate::standard::{Answer, BAD, RANGE, list, string};
use crate::systems::{LIMIT, texts};
use Data::{Array, Int, Text};
use jaba_catalog::Operation::{self, *};
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) fn json(s: &str) -> Result<Value, String> {
    if s.len() > LIMIT {
        return Err(RANGE.into());
    }
    serde_json::from_str(s).map_err(|e| e.to_string())
}
pub(super) struct Rows {
    values: Vec<Data>,
    bytes: usize,
    max: usize,
}
impl Rows {
    pub fn new(n: i64) -> Result<Self, String> {
        if !(1..=65536).contains(&n) {
            return Err(RANGE.into());
        }
        Ok(Self {
            values: vec![],
            bytes: 0,
            max: n as usize,
        })
    }
    pub fn push(&mut self, s: String) -> Result<(), String> {
        self.bytes += s.len();
        if self.bytes > LIMIT || self.values.len() >= self.max {
            return Err(format!("د قطار حد {}", self.max));
        }
        self.values.push(string(s));
        Ok(())
    }
    pub fn finish(self) -> Data {
        list(self.values)
    }
}
fn delimiter(s: &str) -> Result<u8, String> {
    match s.as_bytes() {
        [v] if v.is_ascii() && !matches!(*v, 0 | b'"' | b'\r' | b'\n') => Ok(*v),
        _ => Err("CSV — د بېلوالي نښه وګوره".into()),
    }
}
// csv's default reader accepts unmatched quotes. Reject malformed input
// before parsing, keeping byte offsets for multi-byte field contents.
fn quotes(data: &[u8], sep: u8) -> Result<(), String> {
    let (mut quoted, mut start, mut closed) = (false, true, false);
    let mut i = 0;
    while i < data.len() {
        let c = data[i];
        if quoted {
            if c == b'"' {
                if data.get(i + 1) == Some(&b'"') {
                    i += 1
                } else {
                    quoted = false;
                    closed = true
                }
            }
        } else if c == sep || matches!(c, b'\n' | b'\r') {
            start = true;
            closed = false;
        } else if closed || c == b'"' && !start {
            return Err(format!("CSV — بايټ {i}"));
        } else {
            quoted = c == b'"';
            start = false;
        }
        i += 1;
    }
    if quoted {
        Err(format!("CSV — بايټ {i}"))
    } else {
        Ok(())
    }
}
fn read_csv(s: &str, sep: u8, headers: bool) -> Answer {
    if s.len() > LIMIT {
        return Err(RANGE.into());
    }
    quotes(s.as_bytes(), sep)?;
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(headers)
        .delimiter(sep)
        .from_reader(s.as_bytes());
    let mut rows = Rows::new(65536)?;
    let fields = if headers {
        let names = reader.headers().map_err(|e| e.to_string())?.clone();
        if names.is_empty()
            || names.iter().any(str::is_empty)
            || names.iter().collect::<BTreeSet<_>>().len() != names.len()
        {
            return Err("د CSV سرليک وګوره".into());
        }
        Some(names)
    } else {
        None
    };
    for (i, record) in reader.records().enumerate() {
        let record = record.map_err(|e| format!("CSV قطار {} — {e}", i + 1))?;
        let value = if let Some(names) = &fields {
            Value::Object(
                names
                    .iter()
                    .zip(record.iter())
                    .map(|(k, v)| (k.into(), Value::from(v)))
                    .collect(),
            )
        } else {
            Value::Array(record.iter().map(Value::from).collect())
        };
        rows.push(value.to_string())?
    }
    Ok(rows.finish())
}
fn write_csv(xs: &[Data], sep: u8) -> Answer {
    let mut out = csv::WriterBuilder::new()
        .delimiter(sep)
        .from_writer(Vec::new());
    let mut total = 0;
    for (i, s) in texts(xs)?.into_iter().enumerate() {
        total += s.len();
        if total > LIMIT || i >= 65536 {
            return Err(RANGE.into());
        }
        let row = json(s)?;
        let fields = row.as_array().filter(|v| !v.is_empty()).ok_or(BAD)?;
        let values = fields
            .iter()
            .map(|v| v.as_str().ok_or(BAD))
            .collect::<Result<Vec<_>, _>>()?;
        out.write_record(values)
            .map_err(|e| format!("CSV قطار {} — {e}", i + 1))?
    }
    let bytes = out.into_inner().map_err(|e| e.to_string())?;
    if bytes.len() > LIMIT {
        return Err(RANGE.into());
    }
    String::from_utf8(bytes)
        .map(string)
        .map_err(|e| e.to_string())
}
pub(super) fn execute(op: Operation, args: &[Data]) -> Answer {
    match (op, args) {
        (JsonGet | JsonText | JsonInt, [Text(s), Text(path)]) => {
            let root = json(s)?;
            let value = root
                .pointer(path)
                .ok_or_else(|| format!("JSON «{path}» نشته"))?;
            match op {
                JsonText => value
                    .as_str()
                    .map(string)
                    .ok_or_else(|| format!("JSON «{path}» — ليک")),
                JsonInt => value
                    .as_i64()
                    .map(Int)
                    .ok_or_else(|| format!("JSON «{path}» — پوره شمېره")),
                _ => Ok(string(value.to_string())),
            }
        }
        (JsonPretty, [Text(s)]) => {
            let pretty = serde_json::to_string_pretty(&json(s)?).map_err(|e| e.to_string())?;
            if pretty.len() > LIMIT {
                return Err(RANGE.into());
            }
            Ok(string(pretty))
        }
        (JsonArray, [Array(xs)]) => {
            let mut output = String::from("[");
            for s in texts(xs)? {
                if output.len() > 1 {
                    output.push(',')
                }
                output.push_str(&json(s)?.to_string());
                if output.len() >= LIMIT {
                    return Err(RANGE.into());
                }
            }
            output.push(']');
            Ok(string(output))
        }
        (JsonStream, [Text(s), Int(n)]) => {
            if s.len() > LIMIT {
                return Err(RANGE.into());
            }
            let mut rows = Rows::new(*n)?;
            for item in serde_json::Deserializer::from_str(s).into_iter::<Value>() {
                rows.push(item.map_err(|e| e.to_string())?.to_string())?;
            }
            Ok(rows.finish())
        }
        (CsvRead | CsvObjects, [Text(s), Text(d)]) => read_csv(s, delimiter(d)?, op == CsvObjects),
        (CsvWrite, [Array(xs), Text(d)]) => write_csv(xs, delimiter(d)?),
        _ => Err(BAD.into()),
    }
}
