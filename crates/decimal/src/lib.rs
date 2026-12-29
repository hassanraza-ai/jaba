//! Exact, checked six-place arithmetic shared by the compiler and runtime.
//! The stored i64 measures millionths. Intermediates fit in signed i128.
pub const SCALE: i64 = 1_000_000;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum Fault {
    Overflow = 1,
    Zero = 2,
    NegativePower = 3,
    Precision = 6,
    Invalid = 9,
}
type Result<T> = std::result::Result<T, Fault>;
pub fn magnitude(text: &str) -> Result<u64> {
    let (whole, frac) = text.split_once('.').ok_or(Fault::Invalid)?;
    if frac.len() > 6 {
        return Err(Fault::Precision);
    }
    if whole.is_empty()
        || frac.is_empty()
        || !whole
            .bytes()
            .chain(frac.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return Err(Fault::Invalid);
    }
    let value = whole.parse::<u64>().map_err(|_| Fault::Overflow)?;
    let digits = frac.parse::<u64>().map_err(|_| Fault::Invalid)?;
    value
        .checked_mul(SCALE as u64)
        .and_then(|n| n.checked_add(digits * 10u64.pow(6 - frac.len() as u32)))
        .filter(|n| *n <= 1 << 63)
        .ok_or(Fault::Overflow)
}
pub fn display(value: i64) -> String {
    let n = value.unsigned_abs();
    let units = SCALE as u64;
    let mut s = format!(
        "{}{}.{:06}",
        if value < 0 { "-" } else { "" },
        n / units,
        n % units
    );
    while s.ends_with('0') && !s.ends_with(".0") {
        s.pop();
    }
    s
}
pub fn from_int(n: i64) -> Result<i64> {
    n.checked_mul(SCALE).ok_or(Fault::Overflow)
}
fn narrow(n: i128) -> Result<i64> {
    i64::try_from(n).map_err(|_| Fault::Overflow)
}
fn exact(a: i128, b: i128) -> Result<i64> {
    if b == 0 {
        return Err(Fault::Zero);
    }
    if a % b != 0 {
        return Err(Fault::Precision);
    }
    narrow(a / b)
}
pub fn calculate(op: u8, x: i64, y: i64) -> Result<i64> {
    let (a, b, s) = (i128::from(x), i128::from(y), i128::from(SCALE));
    match op {
        b'+' => narrow(a + b),
        b'-' => narrow(a - b),
        b'*' => exact(a * b, s),
        b'/' => exact(a * s, b),
        b'%' if y == 0 => Err(Fault::Zero),
        b'%' => narrow(a % b),
        b'^' => {
            if y < 0 {
                return Err(Fault::NegativePower);
            }
            let (mut base, mut exponent, mut value) = (x, y, SCALE);
            while exponent > 0 {
                if exponent & 1 == 1 {
                    value = calculate(b'*', value, base)?;
                }
                exponent >>= 1;
                if exponent > 0 {
                    base = calculate(b'*', base, base)?;
                }
            }
            Ok(value)
        }
        _ => Err(Fault::Invalid),
    }
}
/// Round x/y directly to the requested precision, avoiding double rounding.
/// Passing SCALE for y rounds a single stored decimal.
pub fn divide(x: i64, y: i64, places: i64, mode: &str) -> Result<i64> {
    let (q, factor) = rounded(x, y, places, mode)?;
    narrow(q * (i128::from(SCALE) / factor))
}
pub fn integer(x: i64, mode: &str) -> Result<i64> {
    narrow(rounded(x, SCALE, 0, mode)?.0)
}
fn rounded(x: i64, y: i64, places: i64, mode: &str) -> Result<(i128, i128)> {
    if y == 0 {
        return Err(Fault::Zero);
    }
    if !(0..=6).contains(&places) {
        return Err(Fault::Precision);
    }
    let factor = 10i128.pow(places as u32);
    let a = i128::from(x) * factor;
    let b = i128::from(y);
    let mut q = a / b;
    let twice = (a % b).abs() * 2;
    match mode {
        "نږدې" => {
            if twice > b.abs() || twice == b.abs() && q % 2 != 0 {
                q += a.signum() * b.signum()
            }
        }
        "پرېکول" => {}
        _ => return Err(Fault::Precision),
    }
    Ok((q, factor))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn boundaries() {
        for n in [i64::MIN, i64::MAX, -10_001, -1, 0, 1, 10, SCALE] {
            let s = display(n);
            assert_eq!(magnitude(s.trim_start_matches('-')), Ok(n.unsigned_abs()));
        }
        assert_eq!(magnitude("1.0000000"), Err(Fault::Precision));
        assert_eq!(calculate(b'*', i64::MAX, SCALE), Ok(i64::MAX));
        assert_eq!(calculate(b'/', i64::MIN, -SCALE), Err(Fault::Overflow));
        assert_eq!(calculate(b'/', 1, 3), Err(Fault::Precision));
        assert_eq!(calculate(b'%', i64::MIN, -1), Ok(0));
    }
    #[test]
    fn ties() {
        for (n, r) in [(1, 0), (3, 2), (5, 2), (7, 4), (-1, 0), (-3, -2), (-5, -2)] {
            assert_eq!(divide(n, 2, 0, "نږدې"), Ok(r * SCALE));
            assert_eq!(divide(-n, -2, 0, "نږدې"), Ok(r * SCALE));
            assert_eq!(divide(n, 2, 0, "پرېکول"), Ok(n / 2 * SCALE));
        }
        assert_eq!(divide(5, 0, 2, "نږدې"), Err(Fault::Zero));
        assert_eq!(divide(5, 3, 2, "نږدې"), Ok(1_670_000));
    }
}
