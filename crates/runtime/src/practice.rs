//! Browser bridge. Only explicit, in-memory operations can cross this boundary.
//! The interpreter owns its values. Temporary ABI handles live for one call.
use super::*;
use jaba_catalog::{ENTRIES, Operation::*};

pub fn call(name: &str, args: &[Data]) -> Result<Data, u32> {
    let mut values = [EMPTY; 5];
    if args.len() > values.len() {
        return Err(9001);
    }
    for (v, item) in values.iter_mut().zip(args) {
        *v = put(item.clone())
    }
    let [a, b, c, d, e] = values;
    let result = match name {
        "decimal" => numeric::jb_decimal(a),
        "integer" => numeric::jb_integer(a, b),
        "round" => numeric::jb_round(a, b, c),
        "divide" => numeric::jb_divide(a, b, c, d),
        "lines" => input::jb_lines(a),
        "find" => input::jb_find(a, b),
        "maximum" => library::jb_maximum(a),
        "minimum" => library::jb_minimum(a),
        "append" => library::jb_append(a, b),
        "sorted" => library::jb_sorted(a),
        "reversed" => library::jb_reversed(a),
        "parse_int" => library::jb_parse_int(a),
        "split" => library::jb_split(a, b),
        "join" => library::jb_join(a, b),
        "trim" => library::jb_trim(a),
        "replace_text" => library::jb_replace_text(a, b, c),
        "order" => library::jb_order(a),
        "formats" => standard::jb_formats(a, b, c, d, e),
        "standard" | "binary" | "systems" | "quality" => {
            match ENTRIES.get(a.n as usize).map(|entry| entry.op) {
                Some(Now | Elapsed | TarRead | TarList) | None => fault(1502),
                Some(_) if name == "standard" => standard::jb_standard(a, b, c, d, e),
                Some(_) if name == "binary" => standard::jb_binary(a, b, c, d, e),
                Some(PathJoin | PathParts | PathNormal | PathExt | Setting | Flags | Help) => {
                    standard::jb_systems(a, b, c, d, e)
                }
                Some(AssertNum | AssertText | AssertRows | AssertError) => {
                    // SAFETY: the site is a static NUL-terminated string.
                    unsafe { quality::jb_quality(c"practice".as_ptr(), a, b, c, d, e) }
                }
                _ => fault(1502),
            }
        }
        _ => fault(1502),
    };
    let value = if result.tag == 6 {
        Err(5000 + result.n as u32)
    } else {
        read(result).ok_or(9001)
    };
    for v in values {
        jb_drop(v)
    }
    jb_drop(result);
    value
}
