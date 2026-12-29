use jaba_ir::Lit;
use jaba_source::{Res, err};
use jaba_syntax::{E, X};

pub fn eval(e: &E, lookup: &impl Fn(&str) -> Option<Lit>) -> Res<Lit> {
    use Lit::*;
    let bad = || err(e.0, 2010, "د ثابت قيمت حساب سم نه دے").hint("حد، قسم او صفر وګوره");
    let sub = |x: &E| eval(x, lookup);
    Ok(match &e.1 {
        X::Num(n) => Int(*n),
        X::Decimal(n) => Decimal(*n),
        X::Text(t) => Text(t.as_str().into()),
        X::Char(c) => Char(*c),
        X::Bool(x) => Bool(*x),
        X::Name(n) => lookup(n).ok_or_else(bad)?,
        X::Unary("-", x) => match sub(x)? {
            Int(v) => Int(v.checked_neg().ok_or_else(bad)?),
            Decimal(v) => Decimal(v.checked_neg().ok_or_else(bad)?),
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
                (Decimal(a), Decimal(b), o) => match o {
                    "<" => Bool(a < b),
                    ">" => Bool(a > b),
                    "<=" => Bool(a <= b),
                    ">=" => Bool(a >= b),
                    "==" => Bool(a == b),
                    "!=" => Bool(a != b),
                    "+" | "-" | "*" | "/" | "%" => {
                        Decimal(jaba_decimal::calculate(o.as_bytes()[0], a, b).map_err(|_| bad())?)
                    }
                    _ => return Err(bad()),
                },
                (Decimal(a), Int(b), "**") => {
                    Decimal(jaba_decimal::calculate(b'^', a, b).map_err(|_| bad())?)
                }
                (Bool(a), Bool(b), "&&") => Bool(a && b),
                (Bool(a), Bool(b), "||") => Bool(a || b),
                (a, b, o @ ("==" | "!=")) if a.ty() == b.ty() => Bool((a == b) == (o == "==")),
                _ => return Err(bad()),
            }
        }
        _ => return Err(bad()),
    })
}
