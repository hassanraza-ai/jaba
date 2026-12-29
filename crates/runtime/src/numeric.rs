use super::*;
use jaba_decimal::{Fault, SCALE, calculate, divide, from_int};
fn decimal(value: Result<i64, Fault>) -> V {
    match value {
        Ok(n) => put(Data::Decimal(n)),
        Err(e) => fault(e as i64),
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_scaled(op: u8, x: i64, y: i64) -> V {
    decimal(calculate(op, x, y))
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_decimal(v: V) -> V {
    decimal(from_int(v.n))
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_integer(v: V, mode: V) -> V {
    let Some(Data::Text(m)) = read(mode) else {
        return fault(9);
    };
    match jaba_decimal::integer(v.n, &m) {
        Ok(n) => put(Data::Int(n)),
        Err(e) => fault(e as i64),
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_round(v: V, places: V, mode: V) -> V {
    let Some(Data::Text(m)) = read(mode) else {
        return fault(9);
    };
    decimal(divide(v.n, SCALE, places.n, &m))
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_divide(x: V, y: V, places: V, mode: V) -> V {
    let Some(Data::Text(m)) = read(mode) else {
        return fault(9);
    };
    decimal(divide(x.n, y.n, places.n, &m))
}
