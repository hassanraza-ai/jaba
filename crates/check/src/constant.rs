use jaba_ir::Lit;
use jaba_source::{Res, err};
use jaba_syntax::{E, X};
use std::collections::BTreeMap;
pub fn eval(e: &E, names: &BTreeMap<String, Lit>) -> Res<Lit> {
    use Lit::*;
    let bad = || err(e.0, 2010, "د ثابت قيمت حساب سم نه دے").hint("حد، قسم او صفر وګوره");
    let sub = |x: &E| eval(x, names);
    Ok(match &e.1 {
        X::Num(n) => Int(*n),
        X::Text(t) => Text(t.clone()),
        X::Char(c) => Char(*c),
        X::Bool(x) => Bool(*x),
        X::Name(n) => names.get(n).ok_or_else(bad)?.clone(),
        X::Unary("-", x) => match sub(x)? {
            Int(v) => Int(v.checked_neg().ok_or_else(bad)?),
            _ => return Err(bad()),
        },
        X::Unary("!", x) => match sub(x)? {
            Bool(v) => Bool(!v),
            _ => return Err(bad()),
        },
        X::Binary(op, x, y) => {
            let a = sub(x)?;
            if matches!((&a, *op), (Bool(false), "&&") | (Bool(true), "||")) {
                return Ok(a);
            }
            let b = sub(y)?;
            match (a, b, *op) {
                (Int(a), Int(b), o) => match o {
                    "<" => Bool(a < b),
                    ">" => Bool(a > b),
                    "<=" => Bool(a <= b),
                    ">=" => Bool(a >= b),
                    "==" => Bool(a == b),
                    "!=" => Bool(a != b),
                    _ => Int(match o {
                        "+" => a.checked_add(b),
                        "-" => a.checked_sub(b),
                        "*" => a.checked_mul(b),
                        "/" => a.checked_div(b),
                        "%" => a.checked_rem(b),
                        "**" if b >= 0 => {
                            a.checked_pow(u32::try_from(b).unwrap_or(64 + (b % 2) as u32))
                        }
                        _ => None,
                    }
                    .ok_or_else(bad)?),
                },
                (Bool(a), Bool(b), "&&") => Bool(a && b),
                (Bool(a), Bool(b), "||") => Bool(a || b),
                (a, b, o @ ("==" | "!=")) if a.ty() == b.ty() => Bool((a == b) == (o == "==")),
                _ => return Err(bad()),
            }
        }
        _ => return Err(bad()),
    })
}
