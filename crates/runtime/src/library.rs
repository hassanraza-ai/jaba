//! Scalar arrays have homogeneous elements. Sorting uses the standard stable
//! sort. The checked root is replaced only after a new value is available.
use super::*;
use crate::input::{outcome, variant};

fn rearrange(v: V, reverse: bool) -> V {
    let Some(Data::Array(items)) = read(v) else {
        return fault(9);
    };
    let mut sorted = items.to_vec();
    if reverse {
        sorted.reverse()
    } else {
        sorted.sort()
    }
    put(Data::Array(sorted.into()))
}
export_values! {
    jb_sorted(v);
    jb_reversed(v);
    jb_maximum(v);
    jb_minimum(v);
    jb_append(v, w);
    jb_append_mut(v, w);
    jb_replace_text(x, y, z);
    jb_trim(x);
    jb_split(x, y);
    jb_join(x, y);
    jb_parse_int(x);
    jb_order(v);
}

pub(super) fn jb_sorted(v: V) -> V {
    rearrange(v, false)
}
pub(super) fn jb_reversed(v: V) -> V {
    rearrange(v, true)
}
fn extreme(v: V, high: bool) -> V {
    let Some(Data::Array(items)) = read(v) else {
        return fault(9);
    };
    let item = if high {
        items.iter().max()
    } else {
        items.iter().min()
    };
    put(variant(i64::from(item.is_none()), item.cloned()))
}
pub(super) fn jb_maximum(v: V) -> V {
    extreme(v, true)
}
pub(super) fn jb_minimum(v: V) -> V {
    extreme(v, false)
}
pub(super) fn jb_append(v: V, w: V) -> V {
    let status = jb_append_mut(v, w);
    if status.tag == 0 { jb_copy(v) } else { status }
}

// Mutate the existing slot. Only the caller knows whether it still needs
// a second handle to the result. Never consume the root on a fault.
pub(super) fn jb_append_mut(v: V, w: V) -> V {
    if v.tag != 5 {
        return fault(9);
    }
    let Some(elem) = read(w) else { return fault(9) };
    let status = HEAP.with_borrow_mut(|h| {
        let Some(Some(Data::Array(xs))) = h.values.get_mut(v.n as usize) else {
            return Err(fault(9));
        };
        let items = Rc::make_mut(xs);
        items.try_reserve(1).map_err(|_| fault(7))?;
        items.push(elem);
        Ok(())
    });
    status.map_or_else(|e| e, |()| EMPTY)
}
pub(super) fn jb_replace_text(x: V, y: V, z: V) -> V {
    let (Some(Data::Text(s)), Some(Data::Text(from)), Some(Data::Text(to))) =
        (read(x), read(y), read(z))
    else {
        return fault(9);
    };
    if from.is_empty() {
        return put(Data::Text(s));
    }
    let n = s.matches(&*from).count();
    if n.checked_mul(to.len())
        .and_then(|k| k.checked_add(s.len() - n * from.len()))
        .is_none_or(|k| k > 16 * 1024 * 1024)
    {
        return fault(7);
    }
    put(Data::Text(s.replace(&*from, &to).into()))
}
pub(super) fn jb_trim(x: V) -> V {
    let Some(Data::Text(s)) = read(x) else {
        return fault(9);
    };
    put(Data::Text(s.trim().into()))
}
pub(super) fn jb_split(x: V, y: V) -> V {
    let (Some(Data::Text(s)), Some(Data::Text(delimiter))) = (read(x), read(y)) else {
        return fault(9);
    };
    let parts: Box<dyn Iterator<Item = &str>> = if delimiter.is_empty() {
        Box::new(s.graphemes(true))
    } else {
        Box::new(s.split(&*delimiter))
    };
    let data: Vec<_> = parts
        .take(1_000_001)
        .map(|p| Data::Text(p.into()))
        .collect();
    if data.len() > 1_000_000 {
        return fault(7);
    }
    put(Data::Array(data.into()))
}
pub(super) fn jb_join(x: V, y: V) -> V {
    let (Some(Data::Array(items)), Some(Data::Text(delimiter))) = (read(x), read(y)) else {
        return fault(9);
    };
    let mut result = String::new();
    for (i, item) in items.iter().enumerate() {
        let Data::Text(s) = item else { return fault(9) };
        let sep = if i == 0 { "" } else { &*delimiter };
        if result.len() + sep.len() + s.len() > 16 * 1024 * 1024 {
            return fault(7);
        }
        result.push_str(sep);
        result.push_str(s)
    }
    put(Data::Text(result.into()))
}
fn integer(s: &str) -> Result<i64, String> {
    let sign = s.starts_with('-');
    let mut family = None;
    let mut value = 0i64;
    for (at, c) in s.char_indices() {
        if at == 0 && matches!(c, '-' | '+') {
            continue;
        }
        let bad = || format!("ناسمه شمېره، بايټ {at}");
        let base = match c {
            '0'..='9' => '0',
            '۰'..='۹' => '۰',
            '٠'..='٩' => '٠',
            _ => return Err(bad()),
        };
        if family.replace(base).is_some_and(|prior| prior != base) {
            return Err(bad());
        }
        let digit = i64::from(c as u32 - base as u32);
        value = value
            .checked_mul(10)
            .and_then(|n| n.checked_add(if sign { -digit } else { digit }))
            .ok_or_else(bad)?;
    }
    family.map(|_| value).ok_or_else(|| "شمېره وليکه".into())
}
pub(super) fn jb_parse_int(x: V) -> V {
    let Some(Data::Text(s)) = read(x) else {
        return fault(9);
    };
    outcome(integer(&s).map(Data::Int))
}
pub(super) fn jb_order(v: V) -> V {
    let Some(Data::Array(items)) = read(v) else {
        return fault(9);
    };
    let mut order: Vec<_> = (0..items.len()).collect();
    order.sort_by(|&a, &b| items[a].cmp(&items[b]));
    put(Data::Array(
        order
            .into_iter()
            .map(|i| Data::Int(i as i64))
            .collect::<Vec<_>>()
            .into(),
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn append_mut_preserves_alias_and_root_on_failure() {
        let root = put(Data::Array(Rc::new(vec![])));
        let alias = jb_copy(root);
        let item = put(Data::Text("حسن".into()));
        let error = jb_append_mut(root, EMPTY);
        assert_eq!((error.tag, error.n), (6, 9));
        assert_eq!(read(root), read(alias));
        assert_eq!(jb_append_mut(root, item).tag, 0);
        jb_drop(item);
        assert_eq!(read(alias), Some(Data::Array(Rc::new(vec![]))));
        assert_eq!(
            read(root),
            Some(Data::Array(Rc::new(vec![Data::Text("حسن".into())])))
        );
        jb_drop(alias);
        jb_drop(root);
    }

    #[test]
    fn split_delimiters() {
        for (text, separator, expected) in [
            ("1,حسن,,", ",", vec!["1", "حسن", "", ""]),
            ("،پښتو،", "،", vec!["", "پښتو", ""]),
            ("بِ👩‍💻", "", vec!["بِ", "👩‍💻"]),
            ("", "", vec![]),
            ("", ",", vec![""]),
            ("aaab", "aa", vec!["", "ab"]),
        ] {
            let x = put(Data::Text(text.into()));
            let y = put(Data::Text(separator.into()));
            let parts = jb_split(x, y);
            jb_drop(x);
            jb_drop(y);
            let want: Vec<_> = expected.into_iter().map(|s| Data::Text(s.into())).collect();
            assert_eq!(read(parts), Some(Data::Array(want.into())));
            jb_drop(parts);
        }
    }
    #[test]
    fn parse_digits() {
        for s in ["123", "۱۲۳", "١٢٣", "+123"] {
            assert_eq!(integer(s), Ok(123))
        }
        assert_eq!(integer("-9223372036854775808"), Ok(i64::MIN));
        for s in [
            "123x",
            "-",
            "+",
            " 2",
            "۱2",
            "9223372036854775808",
            "-9223372036854775809",
        ] {
            assert!(integer(s).is_err(), "{s}")
        }
        assert!(integer("۱۲x").unwrap_err().ends_with('4'))
    }
}
