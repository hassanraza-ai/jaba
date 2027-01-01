//! A successful empty record, a missing record and an I/O error have
//! distinct representations. Every input is bounded before decoding.
use super::*;
use std::io::BufRead;
#[cfg(not(target_arch = "wasm32"))]
use std::io::Read;
const LIMIT: u64 = 16 * 1024 * 1024;
pub(super) fn variant(tag: i64, field: Option<Data>) -> Data {
    // Option and result variants never need a growable intermediate buffer.
    let fields: Rc<[Data]> = match field {
        Some(item) => Rc::new([item]),
        None => Rc::new([]),
    };
    Data::Record(tag, fields)
}
pub(super) fn outcome(value: Result<Data, String>) -> V {
    put(match value {
        Ok(x) => variant(0, Some(x)),
        Err(s) => variant(1, Some(Data::Text(s.into()))),
    })
}
fn decode(bytes: Vec<u8>) -> Result<Data, String> {
    if bytes.len() as u64 > LIMIT {
        return Err("ليک د 16 MiB نه لوے دے".into());
    }
    String::from_utf8(bytes)
        .map(|s| Data::Text(s.into()))
        .map_err(|e| format!("ناسم UTF-8، بايټ {}", e.utf8_error().valid_up_to()))
}
pub(super) fn line(input: impl BufRead) -> Result<Data, String> {
    let mut buf = Vec::new();
    input
        .take(LIMIT + 3)
        .read_until(b'\n', &mut buf)
        .map_err(|e| format!("لوستل ناکام شول — {e}"))?;
    if buf.is_empty() {
        return Ok(variant(1, None));
    }
    if buf.last() == Some(&b'\n') {
        buf.pop();
        if buf.last() == Some(&b'\r') {
            buf.pop();
        }
    }
    Ok(variant(0, Some(decode(buf)?)))
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_input() -> V {
    outcome(line(std::io::stdin().lock()))
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_read_file(path: V) -> V {
    let Some(Data::Text(name)) = read(path) else {
        return fault(9);
    };
    let mut bytes = Vec::new();
    let result = std::fs::File::open(name.as_ref())
        .and_then(|file| file.take(LIMIT + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("فايل لوستل ناکام شول — {e}"))
        .and_then(|_| decode(bytes));
    outcome(result)
}
export_values! {
    jb_lines(s);
    jb_find(items, item);
}

pub(super) fn jb_lines(s: V) -> V {
    let Some(Data::Text(s)) = read(s) else {
        return fault(9);
    };
    put(Data::Array(
        s.lines()
            .map(|v| Data::Text(v.into()))
            .collect::<Vec<_>>()
            .into(),
    ))
}
pub(super) fn jb_find(items: V, item: V) -> V {
    let (Some(Data::Array(values)), Some(x)) = (read(items), read(item)) else {
        return fault(9);
    };
    put(match values.iter().position(|y| y == &x) {
        None => variant(1, None),
        Some(index) => variant(0, Some(Data::Int(index as i64))),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variant_owns_exactly_its_payload() {
        let text: Rc<str> = "شمېره".into();
        let v = variant(1, Some(Data::Text(Rc::clone(&text))));
        assert_eq!(Rc::strong_count(&text), 2);
        let Data::Record(1, fields) = v else { panic!() };
        assert_eq!(&*fields, &[Data::Text("شمېره".into())]);
        drop(fields);
        assert_eq!(Rc::strong_count(&text), 1);
        assert!(matches!(variant(1, None), Data::Record(1, xs) if xs.is_empty()));
    }

    #[test]
    fn input_states() {
        assert_eq!(line(&b""[..]), Ok(variant(1, None)));
        assert_eq!(
            line(&b"\r\n"[..]),
            Ok(variant(0, Some(Data::Text("".into()))))
        );
        assert_eq!(
            line("حسن".as_bytes()),
            Ok(variant(0, Some(Data::Text("حسن".into()))))
        );
        assert!(line(&b"x\xff"[..]).unwrap_err().contains("1"));
    }
}
