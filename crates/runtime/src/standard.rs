//! Implementations of the standard catalog. Callers borrow arguments and
//! receive an independent value or a checked failure.
use super::*;
use crate::input::{outcome, variant};
use Data::{Array, Bool, Decimal, Int, Text};
use chrono::{DateTime, Datelike, Days, NaiveDate, Utc};
use jaba_catalog::{ENTRIES, Operation, Shape};
use jaba_decimal::SCALE;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use unicode_normalization::UnicodeNormalization;
pub(super) type Answer = Result<Data, String>;
pub(super) const BAD: &str = "د قيمت قسم سم نه دے";
pub(super) const RANGE: &str = "قيمت د حد نه بهر دے";
pub(super) fn string(s: impl Into<Rc<str>>) -> Data {
    Text(s.into())
}
pub(super) fn list(items: impl IntoIterator<Item = Data>) -> Data {
    Array(items.into_iter().collect::<Vec<_>>().into())
}
pub(super) fn ints(v: &[Data]) -> Result<Vec<i64>, String> {
    v.iter()
        .map(|i| {
            if let Int(n) = i {
                Ok(*n)
            } else {
                Err(BAD.into())
            }
        })
        .collect()
}
pub(super) fn maybe(x: Option<Data>) -> Data {
    variant(i64::from(x.is_none()), x)
}
pub(super) fn decode(values: &[Data]) -> Answer {
    let mut bytes = Vec::with_capacity(values.len());
    for (i, x) in values.iter().enumerate() {
        let Int(n) = x else { return Err(BAD.into()) };
        bytes.push(u8::try_from(*n).map_err(|_| format!("ناسم بايټ {i}"))?)
    }
    String::from_utf8(bytes)
        .map(string)
        .map_err(|e| format!("ناسم UTF-8، بايټ {}", e.utf8_error().valid_up_to()))
}
fn localized(s: &str) -> Data {
    string(
        s.chars()
            .map(|c| match c {
                '0'..='9' => char::from_u32('۰' as u32 + (c as u32 - '0' as u32)).unwrap_or(c),
                _ => c,
            })
            .collect::<String>(),
    )
}
fn latin_digits(s: &str) -> Data {
    let text = s
        .chars()
        .map(|c| {
            let start = match c {
                '٠'..='٩' => '٠',
                '۰'..='۹' => '۰',
                _ => return c,
            };
            char::from(b'0' + (c as u32 - start as u32) as u8)
        })
        .collect::<String>();
    string(text)
}
fn digits(s: &str, decimal: bool) -> Result<String, String> {
    let mut family = None;
    let mut out = String::new();
    for (at, c) in s.char_indices() {
        if at == 0 && matches!(c, '+' | '-') || decimal && c == '.' {
            out.push(c);
            continue;
        }
        let invalid = || format!("ناسمه شمېره، بايټ {at}");
        let first = match c {
            '0'..='9' => '0',
            '٠'..='٩' => '٠',
            '۰'..='۹' => '۰',
            _ => return Err(invalid()),
        };
        if family.replace(first).is_some_and(|x| x != first) {
            return Err(invalid());
        }
        out.push(char::from(b'0' + (c as u32 - first as u32) as u8));
    }
    Ok(out)
}
fn decimal(s: &str) -> Answer {
    let normalized = digits(s, true)?;
    let mag = normalized.strip_prefix(['+', '-']).unwrap_or(&normalized);
    let mag = jaba_decimal::magnitude(mag).map_err(|_| "ناسمه اعشاري شمېره")?;
    let sign = if normalized.starts_with('-') { -1 } else { 1 };
    i64::try_from(i128::from(mag) * sign)
        .map(Decimal)
        .map_err(|_| RANGE.into())
}
fn real(x: f64) -> Answer {
    let n = (x * SCALE as f64).round_ties_even();
    if !n.is_finite() || n < i64::MIN as f64 || n >= -(i64::MIN as f64) {
        Err(RANGE.into())
    } else {
        Ok(Decimal(n as i64))
    }
}
fn ratio(sum: i128, count: i128) -> Answer {
    let n = sum.checked_mul(i128::from(SCALE)).ok_or(RANGE)?;
    let mut whole = n / count;
    let twice = (n % count).abs() * 2;
    if twice > count || twice == count && whole % 2 != 0 {
        whole += n.signum()
    }
    i64::try_from(whole).map(Decimal).map_err(|_| RANGE.into())
}
fn stats(op: Operation, mut xs: Vec<i64>, tail: &[Data]) -> Answer {
    use Operation::*;
    if op == Running {
        let mut total = 0i64;
        for x in &mut xs {
            total = total.checked_add(*x).ok_or(RANGE)?;
            *x = total
        }
        return Ok(list(xs.into_iter().map(Int)));
    }
    if op == Frequencies {
        let mut counts = BTreeMap::new();
        for x in xs {
            *counts.entry(x).or_insert(0i64) += 1
        }
        return Ok(list(
            counts.into_iter().flat_map(|(key, n)| [Int(key), Int(n)]),
        ));
    }
    let n = xs.len();
    if n == 0 {
        return Err("لړۍ تشه ده".into());
    }
    match op {
        Mean => ratio(xs.iter().map(|&x| i128::from(x)).sum(), n as i128),
        Median => {
            xs.sort_unstable();
            ratio(i128::from(xs[(n - 1) / 2]) + i128::from(xs[n / 2]), 2)
        }
        Quantile => {
            let [Int(q @ 0..=100)] = tail else {
                return Err(RANGE.into());
            };
            xs.sort_unstable();
            let i = (n - 1) * (*q as usize);
            ratio(
                i128::from(xs[i / 100]) * (100 - i % 100) as i128
                    + i128::from(xs[i.div_ceil(100)]) * (i % 100) as i128,
                100,
            )
        }
        Variance => {
            let mut mean = 0.0;
            let mut sum = 0.0;
            let base = i128::from(xs[0]);
            for (i, x) in xs.into_iter().enumerate() {
                let x = (i128::from(x) - base) as f64;
                let d = x - mean;
                mean += d / (i + 1) as f64;
                sum += d * (x - mean);
            }
            real(sum / n as f64)
        }
        _ => Err(BAD.into()),
    }
}
// Version 1 of the classroom simulator, with rejection sampling to avoid
// modulo bias. Never use a repeatable sequence for security decisions.
pub(super) struct Sequence(pub u64);
impl Sequence {
    pub(super) fn below(&mut self, bound: u64) -> u64 {
        loop {
            self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^= z >> 31;
            if z >= bound.wrapping_neg() % bound {
                return z % bound;
            }
        }
    }
}
// The source integers are signed 64-bit even on a 32-bit browser.
// Never narrow an unchecked index or split a UTF-8 sequence.
fn text_range(op: Operation, s: &str, start: i64, end: i64) -> Answer {
    let start = usize::try_from(start).map_err(|_| RANGE)?;
    let end = usize::try_from(end).map_err(|_| RANGE)?;
    if end < start || end > s.len() {
        return Err(RANGE.into());
    }
    fn positions(
        mut offsets: impl Iterator<Item = usize>,
        start: usize,
        end: usize,
    ) -> Result<(usize, usize), &'static str> {
        let first = offsets.nth(start).ok_or(RANGE)?;
        let last = if start == end {
            first
        } else {
            offsets.nth(end - start - 1).ok_or(RANGE)?
        };
        Ok((first, last))
    }
    let (a, b) = match op {
        Operation::Slice => positions(
            s.grapheme_indices(true).map(|(i, _)| i).chain([s.len()]),
            start,
            end,
        )?,
        Operation::ScalarSlice => positions(
            s.char_indices().map(|(i, _)| i).chain([s.len()]),
            start,
            end,
        )?,
        Operation::ByteSlice => (start, end),
        _ => unreachable!(),
    };
    s.get(a..b)
        .map(string)
        .ok_or_else(|| "د UTF-8 د حرف په منځ کښې بايټ مه ټاکه".into())
}

fn execute(op: Operation, args: &[Data]) -> Answer {
    use Operation::*;
    match (op, args) {
        (Bytes, [Text(s)]) => Ok(list(s.bytes().map(|b| Int(i64::from(b))))),
        (Decode, [Array(v)]) => decode(v),
        (Valid, [Array(v)]) => Ok(Bool(decode(v).is_ok())),
        (Codepoints, [Text(s)]) => Ok(Int(s.chars().count() as i64)),
        (ByteLength, [Text(s)]) => Ok(Int(s.len() as i64)),
        (Slice | ByteSlice | ScalarSlice, [Text(s), Int(i), Int(j)]) => text_range(op, s, *i, *j),
        (Starts, [Text(s), Text(prefix)]) => Ok(Bool(s.starts_with(&**prefix))),
        (Ends, [Text(s), Text(suffix)]) => Ok(Bool(s.ends_with(&**suffix))),
        (Normalize, [Text(s)]) => Ok(string(s.nfc().collect::<String>())),
        (Compare, [Text(a), Text(b)]) => Ok(Int(a.cmp(b) as i64)),
        (Match, [Text(s), Text(pattern)]) => {
            let re = regex::RegexBuilder::new(pattern)
                .size_limit(2 * 1024 * 1024)
                .build()
                .map_err(|e| format!("ناسمه بڼه — {e}"))?;
            let Some(c) = re.captures(s) else {
                return Ok(maybe(None));
            };
            let mut budget = 16 * 1024 * 1024usize;
            let mut parts = vec![];
            for m in c.iter() {
                let t = m.map_or("", |x| x.as_str());
                budget = budget.checked_sub(t.len()).ok_or(RANGE)?;
                parts.push(string(t))
            }
            Ok(maybe(Some(list(parts))))
        }
        (LatinDigits, [Text(s)]) => Ok(latin_digits(s)),
        (LocalDigits, [Text(s)]) => Ok(localized(s)),
        (Isolate, [Text(s)]) => Ok(string(format!("\u{2068}{s}\u{2069}"))),
        (ParseDecimal, [Text(s)]) => decimal(s),
        (BigAdd | BigMultiply, [Text(a), Text(b)]) => {
            let parse = |s: &str| {
                if s.len() > 32768 {
                    return Err(RANGE.to_owned());
                }
                digits(s, false)?
                    .parse::<num_bigint::BigInt>()
                    .map_err(|_| "ناسمه شمېره".to_string())
            };
            let (x, y) = (parse(a)?, parse(b)?);
            Ok(string(if op == BigAdd { x + y } else { x * y }.to_string()))
        }
        (Absolute, [Int(x)]) => x.checked_abs().map(Int).ok_or_else(|| RANGE.into()),
        (Root | Log | Cos | Sin, [Decimal(d)]) => {
            let x = *d as f64 / SCALE as f64;
            real(match op {
                Root => x.sqrt(),
                Log => x.ln(),
                Cos => x.cos(),
                _ => x.sin(),
            })
        }
        (Pi, []) => real(std::f64::consts::PI),
        (Mean | Median | Quantile | Variance | Running | Frequencies, [Array(xs), tail @ ..]) => {
            stats(op, ints(xs)?, tail)
        }
        (Draw, [Int(seed), Int(bound)]) => {
            if *bound <= 0 {
                return Err(RANGE.into());
            }
            Ok(Int(Sequence(*seed as u64).below(*bound as u64) as i64))
        }
        (Shuffle | Sample, [Array(xs), Int(seed), rest @ ..]) => {
            let count = match rest {
                [] => xs.len(),
                [Int(n)] if *n >= 0 && *n as usize <= xs.len() => *n as usize,
                _ => return Err(RANGE.into()),
            };
            let mut v = xs.to_vec();
            let mut r = Sequence(*seed as u64);
            for i in (1..v.len()).rev() {
                v.swap(i, r.below(i as u64 + 1) as usize)
            }
            v.truncate(count);
            Ok(list(v))
        }
        (Date, [Text(s)]) => {
            let date = NaiveDate::parse_from_str(&digits_date(s)?, "%Y-%m-%d")
                .map_err(|_| "ناسمه نېټه")?;
            Ok(localized(&date.format("%Y-%m-%d").to_string()))
        }
        (DateShift, [Text(s), Int(n)]) => {
            let date = NaiveDate::parse_from_str(&digits_date(s)?, "%Y-%m-%d")
                .map_err(|_| "ناسمه نېټه")?;
            if date.year() < 1 {
                return Err(RANGE.into());
            }
            let days = Days::new(n.unsigned_abs());
            let shifted = if *n < 0 {
                date.checked_sub_days(days)
            } else {
                date.checked_add_days(days)
            }
            .filter(|d| (1..=9999).contains(&d.year()))
            .ok_or(RANGE)?;
            Ok(localized(&shifted.format("%Y-%m-%d").to_string()))
        }
        (Zone, [Int(seconds), Text(name)]) => {
            let zone = name.parse::<chrono_tz::Tz>().map_err(|_| "ناسمه سيمه")?;
            let utc = DateTime::<Utc>::from_timestamp(*seconds, 0).ok_or(RANGE)?;
            Ok(string(utc.with_timezone(&zone).to_rfc3339()))
        }
        (Instant, [Text(s)]) => DateTime::parse_from_rfc3339(s)
            .map(|dt| Int(dt.timestamp()))
            .map_err(|_| "ناسم وخت".into()),
        (Now, []) => Ok(Int(super::quality::now())),
        (Elapsed, []) => {
            static START: OnceLock<std::time::Instant> = OnceLock::new();
            Ok(Int(START
                .get_or_init(std::time::Instant::now)
                .elapsed()
                .as_micros() as i64))
        }
        (Duration, [Int(a), Int(b)]) => b.checked_sub(*a).map(Int).ok_or_else(|| RANGE.into()),
        _ => super::collections::execute(op, args),
    }
}
fn digits_date(s: &str) -> Result<String, String> {
    let pieces = s
        .split('-')
        .map(|p| digits(p, false))
        .collect::<Result<Vec<_>, _>>()?;
    if pieces.len() != 3 || pieces.iter().map(String::len).ne([4, 2, 2]) {
        return Err("ناسمه نېټه".into());
    }
    Ok(pieces.join("-"))
}
macro_rules! group {
    ($name:ident, $run:path) => {
        #[cfg(not(target_arch = "wasm32"))]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name(id: V, a: V, b: V, c: V, d: V) -> V {
            dispatch(id, [a, b, c, d], $run)
        }
        #[cfg(target_arch = "wasm32")]
        pub(super) fn $name(id: V, a: V, b: V, c: V, d: V) -> V {
            dispatch(id, [a, b, c, d], $run)
        }
    };
}
group!(jb_standard, execute);
#[cfg(not(target_arch = "wasm32"))]
group!(jb_graphics, super::graphics::execute);
#[cfg(not(target_arch = "wasm32"))]
group!(jb_sound, super::sound::execute);
#[cfg(not(target_arch = "wasm32"))]
group!(jb_devices, super::devices::execute);
#[cfg(not(target_arch = "wasm32"))]
group!(jb_network, super::network::execute);
#[cfg(not(target_arch = "wasm32"))]
group!(jb_web, super::web::execute);
#[cfg(not(target_arch = "wasm32"))]
group!(jb_socket, super::network::socket);
group!(jb_systems, super::systems::execute);
group!(jb_formats, super::formats::execute);
group!(jb_binary, super::binary::execute);
#[cfg(not(target_arch = "wasm32"))]
group!(jb_database, super::database::execute);
pub(super) fn dispatch(id: V, inputs: [V; 4], run: impl FnOnce(Operation, &[Data]) -> Answer) -> V {
    let Some(entry) = ENTRIES.get(id.n as usize) else {
        return fault(9);
    };
    let Some(args) = inputs
        .into_iter()
        .take(entry.args.len())
        .map(read)
        .collect::<Option<Vec<_>>>()
    else {
        return fault(9);
    };
    // Propagate an orderly process exit through the normal cleanup path.
    if entry.op == Operation::Exit
        && let [Int(status @ 0..=255)] = args.as_slice()
    {
        return fault(1000 + status);
    }
    let r = run(entry.op, &args);
    #[cfg(not(target_arch = "wasm32"))]
    if super::tasks::cancelled() {
        return fault(11);
    }
    if matches!(entry.result, Shape::Checked(_)) {
        outcome(r)
    } else {
        r.map_or_else(|_| fault(9), put)
    }
}
