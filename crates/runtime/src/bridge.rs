//! Versioned value interface. The compiler never exposes a runtime heap slot.
//! Foreign libraries are trusted native code. Validating foreign buffers
//! cannot establish the validity of their backing allocation.
use super::*;
use crate::input::outcome;
use std::ffi::{CStr, c_char, c_void};
use std::ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Value {
    tag: i64,
    number: i64,
    data: *const c_void,
    len: usize,
}
const NIL: Value = Value {
    tag: 0,
    number: 0,
    data: ptr::null(),
    len: 0,
};
const LIMIT: usize = 16 * 1024 * 1024;
fn buffer<T>(tag: i64, items: Vec<T>) -> Value {
    let len = items.len();
    if len == 0 {
        return Value { tag, ..NIL };
    }
    Value {
        tag,
        data: Box::into_raw(items.into_boxed_slice()).cast(),
        len,
        ..NIL
    }
}
fn encode(data: &Data) -> Result<Value, i32> {
    let (tag, number) = match data {
        Data::Int(n) => (1, *n),
        Data::Decimal(n) => (8, *n),
        Data::Bool(b) => (2, i64::from(*b)),
        Data::Text(s) if s.len() <= LIMIT => return Ok(buffer(4, s.as_bytes().to_vec())),
        Data::Array(xs) if xs.len() <= LIMIT / 8 => {
            let v = xs
                .iter()
                .map(|x| match x {
                    Data::Int(n) => Ok(*n),
                    _ => Err(2),
                })
                .collect::<Result<Vec<i64>, i32>>()?;
            return Ok(buffer(5, v));
        }
        _ => return Err(2),
    };
    Ok(Value { tag, number, ..NIL })
}
impl Value {
    /// # Safety
    /// The producer guarantees a valid, initialized, correctly typed input
    /// range which remains live and immutable for this borrow.
    unsafe fn view<T>(&self) -> Result<&[T], i32> {
        if self.len == 0 {
            return Ok(&[]);
        }
        let p = self.data.cast::<T>();
        if p.is_null() || !p.is_aligned() || self.len > LIMIT / std::mem::size_of::<T>() {
            return Err(1);
        }
        // SAFETY: caller supplies valid backing memory. Bounds checked above.
        Ok(unsafe { std::slice::from_raw_parts(p, self.len) })
    }
    unsafe fn decode(&self) -> Result<Data, i32> {
        Ok(match self.tag {
            1 => Data::Int(self.number),
            2 if matches!(self.number, 0 | 1) => Data::Bool(self.number != 0),
            8 => Data::Decimal(self.number),
            // SAFETY: decode is called only within the foreign buffer lifetime.
            4 => Data::Text(
                std::str::from_utf8(unsafe { self.view::<u8>() }?)
                    .map_err(|_| 3)?
                    .into(),
            ),
            // SAFETY: each typed view is copied before calling the releaser.
            5 => Data::Array(Rc::new(
                unsafe { self.view::<i64>() }?
                    .iter()
                    .copied()
                    .map(Data::Int)
                    .collect(),
            )),
            9 => Data::Array(Rc::new(
                unsafe { self.view::<u8>() }?
                    .iter()
                    .map(|&x| Data::Int(i64::from(x)))
                    .collect(),
            )),
            _ => return Err(2),
        })
    }
}
/// # Safety
/// The compiler supplies distinct live slots. Buffer validity is the
/// external caller's responsibility, as documented in the generated header.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jb_from_v1(input: *const Value, tag: i64, out: *mut V) -> i32 {
    if input.is_null() || out.is_null() {
        return 1;
    }
    // SAFETY: validated external caller contract.
    let v = unsafe { &*input };
    if v.tag != tag && !(tag == 5 && v.tag == 9) {
        return 2;
    }
    // SAFETY: from_v1 does not retain pointers after the return.
    match unsafe { v.decode() } {
        Ok(data) => {
            unsafe { out.write(put(data)) };
            0
        }
        Err(code) => code,
    }
}
/// # Safety
/// The compiler supplies an initialized, writable output slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jb_to_v1(v: V, wrapped: i32, out: *mut Value) -> i32 {
    if out.is_null() {
        return 1;
    }
    if v.tag == 0 {
        return 0;
    }
    let Some(data) = read(v) else { return 2 };
    let (status, data) = match &data {
        Data::Record(tag, fields) if wrapped != 0 => {
            if *tag == 1 && wrapped == 2 {
                return 11;
            }
            let Some(first) = fields.first() else {
                return 2;
            };
            (if *tag == 1 { 10 } else { 0 }, first)
        }
        _ => (0, &data),
    };
    match encode(data) {
        Ok(value) => {
            unsafe { out.write(value) };
            status
        }
        Err(code) => code,
    }
}
/// # Safety
/// Only pass a writable slot returned by this copy of the runtime. Do not
/// release a borrowed argument or a copied alias of a released buffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jb_release_v1(p: *mut Value) {
    if p.is_null() {
        return;
    }
    // SAFETY: this slot was uniquely returned by encode and is cleared here.
    let old = unsafe { ptr::replace(p, NIL) };
    if old.data.is_null() {
        return;
    }
    unsafe {
        match old.tag {
            4 => drop(Box::from_raw(ptr::slice_from_raw_parts_mut(
                old.data as *mut u8,
                old.len,
            ))),
            5 => drop(Box::from_raw(ptr::slice_from_raw_parts_mut(
                old.data as *mut i64,
                old.len,
            ))),
            _ => (),
        }
    }
}
#[derive(Default)]
struct Arguments(Vec<Value>);
impl Drop for Arguments {
    fn drop(&mut self) {
        // SAFETY: encode created every slot in this private vector.
        for v in &mut self.0 {
            unsafe { jb_release_v1(v) }
        }
    }
}
type Call = unsafe extern "C" fn(*const Value, usize, *mut Value) -> i32;
type Release = unsafe extern "C" fn(*mut Value);
unsafe fn native(path: &str, symbol: &str, args: &[V], tag: i64) -> Result<Data, String> {
    let mut inputs = Arguments::default();
    for v in args {
        let value = read(*v).ok_or("ناسم قيمت")?;
        inputs.0.push(encode(&value).map_err(|_| "ناسم قيمت")?)
    }
    // SAFETY: loading a native library is an explicit trusted boundary.
    // The manifest requires functions matching JabaFunction and the v1
    // release signature. Neither symbol escapes the library's lifetime.
    unsafe {
        let lib = libloading::Library::new(path).map_err(|e| e.to_string())?;
        let call = lib
            .get::<Call>(symbol.as_bytes())
            .map_err(|e| e.to_string())?;
        let release = lib
            .get::<Release>(b"jaba_v1_release")
            .map_err(|e| e.to_string())?;
        let mut out = NIL;
        let code = call(inputs.0.as_ptr(), inputs.0.len(), &mut out);
        let result = if code != 0 {
            let msg = if out.tag == 4 {
                out.decode().ok().map(|d| d.render()).unwrap_or_default()
            } else {
                String::new()
            };
            Err(format!("غلطي {code} {msg}"))
        } else if out.tag != tag && !(tag == 5 && out.tag == 9) {
            Err("د نتيجې قسم ناسم دے".into())
        } else {
            out.decode().map_err(|e| format!("ناسم قيمت {e}"))
        };
        release(&mut out);
        result
    }
}
/// # Safety
/// Generated code provides null-terminated names and a live scratch array.
/// The loaded library and its symbols must satisfy the v1 ABI.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jb_foreign(
    python: *const c_char,
    timeout_ms: u32,
    path: *const c_char,
    alias: *const c_char,
    symbol: *const c_char,
    items: *const V,
    count: usize,
    tag: i64,
) -> V {
    // SAFETY: each constant is generated as a terminated byte array. Scratch
    // has room for the largest call and always holds at least one slot.
    let (path, alias, symbol, args) = unsafe {
        (
            CStr::from_ptr(path).to_string_lossy(),
            CStr::from_ptr(alias).to_string_lossy(),
            CStr::from_ptr(symbol).to_string_lossy(),
            std::slice::from_raw_parts(items, count),
        )
    };
    // SAFETY: interpreter name is another compiler-generated C string.
    let exe = unsafe { CStr::from_ptr(python) }.to_string_lossy();
    let answer = if exe.is_empty() {
        unsafe { native(&path, &symbol, args, tag) }
    } else {
        crate::python::run(&exe, timeout_ms, &path, &symbol, args, tag)
            .map_err(|e| format!("{exe} — {e}"))
    };
    outcome(answer.map_err(|e| format!("{alias} ({symbol}) — {path} — {e}")))
}
