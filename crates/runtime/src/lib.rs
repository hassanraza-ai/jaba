//! Each worker owns its heap slots. No Rust pointer is exposed as a Jaba
//! integer. A frame releases its opaque slots on every exit edge.
// Practice invokes the shared implementations directly in Rust. Only
// native C callers pass two-word V structures across an ABI boundary.
macro_rules! export_values {
    ($($name:ident($($arg:ident),+);)+) => {
        #[cfg(not(target_arch = "wasm32"))]
        mod native_exports {
            use super::V;
            $(
                #[unsafe(no_mangle)]
                pub extern "C" fn $name($($arg: V),+) -> V {
                    super::$name($($arg),+)
                }
            )+
        }
    };
}

#[cfg(not(target_arch = "wasm32"))]
mod algorithms;
mod binary;
#[cfg(not(target_arch = "wasm32"))]
mod bridge;
mod collections;
#[cfg(not(target_arch = "wasm32"))]
mod database;
#[cfg(not(target_arch = "wasm32"))]
mod debug;
#[cfg(not(target_arch = "wasm32"))]
mod devices;
mod formats;
#[cfg(not(target_arch = "wasm32"))]
mod graphics;
mod input;
mod library;
#[cfg(feature = "slot-metrics")]
mod metrics;
#[cfg(not(target_arch = "wasm32"))]
mod network;
mod numeric;
#[cfg(target_arch = "wasm32")]
pub mod practice;
#[cfg(not(target_arch = "wasm32"))]
mod python;
mod quality;
#[cfg(not(target_arch = "wasm32"))]
mod sound;
mod standard;
mod systems;
#[cfg(not(target_arch = "wasm32"))]
mod tasks;
#[cfg(not(target_arch = "wasm32"))]
mod web;
use std::{cell::RefCell, io::Write, rc::Rc};
use unicode_segmentation::UnicodeSegmentation;
#[cfg(target_arch = "wasm32")]
pub use values::Data;
#[cfg(not(target_arch = "wasm32"))]
use values::Data;
mod values {
    use super::*;
    #[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
    pub enum Data {
        #[cfg(not(target_arch = "wasm32"))]
        Resource(tasks::Handle),
        Int(i64),
        Decimal(i64),
        Bool(bool),
        Char(char),
        Text(Rc<str>),
        Array(Rc<Vec<Data>>),
        Set(Rc<std::collections::BTreeSet<collections::Key>>),
        Dictionary(Rc<std::collections::BTreeMap<collections::Key, Data>>),
        Record(i64, Rc<[Data]>),
    }
}
impl Data {
    pub fn render(&self) -> String {
        match self {
            Self::Int(n) => n.to_string(),
            Self::Decimal(n) => jaba_decimal::display(*n),
            Self::Bool(b) => if *b { "سم" } else { "ناسم" }.to_string(),
            Self::Char(c) => c.to_string(),
            Self::Text(s) => s.to_string(),
            #[cfg(not(target_arch = "wasm32"))]
            Self::Resource(_) => String::new(),
            Self::Array(_) | Self::Set(_) | Self::Dictionary(_) | Self::Record(..) => String::new(),
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V {
    tag: i64,
    n: i64,
}
const EMPTY: V = V { tag: 0, n: 0 };
fn fault(n: i64) -> V {
    V { tag: 6, n }
}
#[derive(Default)]
struct Store {
    values: Vec<Option<Data>>,
    free: Vec<usize>,
}
thread_local! {static HEAP:RefCell<Store>=RefCell::default();}
fn read(v: V) -> Option<Data> {
    match v.tag {
        1 => Some(Data::Int(v.n)),
        8 => Some(Data::Decimal(v.n)),
        2 => Some(Data::Bool(v.n != 0)),
        3 => char::from_u32(v.n as u32).map(Data::Char),
        4 | 5 | 7 => HEAP.with_borrow(|h| h.values.get(v.n as usize)?.clone()),
        _ => None,
    }
}
fn put(value: Data) -> V {
    match value {
        Data::Int(n) => V { tag: 1, n },
        Data::Decimal(n) => V { tag: 8, n },
        Data::Bool(b) => V {
            tag: 2,
            n: b as i64,
        },
        Data::Char(c) => V {
            tag: 3,
            n: c as i64,
        },
        _ => HEAP.with_borrow_mut(|h| {
            let tag = match value {
                Data::Text(_) => 4,
                Data::Record(..) => 7,
                _ => 5,
            };
            #[cfg(feature = "slot-metrics")]
            metrics::allocation(&value, h.values.len() - h.free.len() + 1);
            let id = if let Some(i) = h.free.pop() {
                h.values[i] = Some(value);
                i
            } else {
                h.values.push(Some(value));
                h.values.len() - 1
            };
            V { tag, n: id as i64 }
        }),
    }
}
#[cfg(not(target_arch = "wasm32"))]
mod native_exports {
    use super::V;
    #[unsafe(no_mangle)]
    pub extern "C" fn jb_drop(v: V) {
        super::jb_drop(v)
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn jb_copy(v: V) -> V {
        super::jb_copy(v)
    }
}
pub fn jb_drop(v: V) {
    #[cfg(feature = "slot-metrics")]
    metrics::drop_call();
    if matches!(v.tag, 4 | 5 | 7) {
        HEAP.with_borrow_mut(|h| {
            let id = v.n as usize;
            if h.values.get_mut(id).and_then(Option::take).is_some() {
                #[cfg(feature = "slot-metrics")]
                metrics::release();
                h.free.push(id)
            }
        })
    }
}
pub fn jb_copy(v: V) -> V {
    #[cfg(feature = "slot-metrics")]
    metrics::copy();
    if v.tag < 4 {
        v
    } else {
        read(v).map_or(fault(9), put)
    }
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_live() -> usize {
    let live = HEAP.with_borrow(|h| h.values.len() - h.free.len());
    #[cfg(feature = "slot-metrics")]
    metrics::report(live);
    live
}
/// # Safety
/// The generated caller passes a non-null address of a live byte array
/// containing at least len initialized bytes for the duration of this call.
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jb_text(bytes: *const u8, len: usize) -> V {
    // SAFETY: generated literal storage outlives the copy.
    let data = unsafe { std::slice::from_raw_parts(bytes, len) };
    std::str::from_utf8(data).map_or(fault(9), |s| put(Data::Text(s.into())))
}
/// # Safety
/// The caller owns a contiguous initialized V array for the whole call.
/// Empty lists use a one-element sentinel with a logical length of zero.
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jb_list(items: *const V, len: usize, format: i32) -> V {
    // SAFETY: the generated C array provides exactly these slots.
    let slice = unsafe { std::slice::from_raw_parts(items, len) };
    let mut text = String::new();
    let mut data = Vec::new();
    for &v in slice {
        let Some(x) = read(v) else { return fault(9) };
        if format != 0 {
            let part = x.render();
            if text.len().saturating_add(part.len()) > 64 * 1024 * 1024 {
                return fault(7);
            }
            text.push_str(&part)
        } else {
            data.push(x)
        }
    }
    if format != 0 {
        put(Data::Text(text.into()))
    } else {
        put(Data::Array(data.into()))
    }
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_index(v: V, i: V) -> V {
    if let Some(Data::Array(a)) = read(v) {
        a.get(i.n as usize).cloned().map_or(fault(4), put)
    } else {
        fault(9)
    }
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_equal(a: V, b: V) -> i32 {
    (read(a) == read(b)) as i32
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_len(v: V) -> V {
    match read(v) {
        Some(Data::Text(s)) => put(Data::Int(s.graphemes(true).count() as i64)),
        Some(Data::Array(a)) => put(Data::Int(a.len() as i64)),
        _ => fault(9),
    }
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_sum(v: V) -> V {
    let Some(Data::Array(a)) = read(v) else {
        return fault(9);
    };
    let mut n = 0i64;
    let mut decimal = false;
    for x in a.iter() {
        let term = match x {
            Data::Int(i) => *i,
            Data::Decimal(i) => {
                decimal = true;
                *i
            }
            _ => return fault(9),
        };
        let Some(next) = n.checked_add(term) else {
            return fault(1);
        };
        n = next;
    }
    put(if decimal {
        Data::Decimal(n)
    } else {
        Data::Int(n)
    })
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_count(v: V, w: V) -> V {
    match (read(v), read(w)) {
        (Some(Data::Array(a)), Some(x)) => {
            put(Data::Int(a.iter().filter(|y| **y == x).count() as i64))
        }
        _ => fault(9),
    }
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_print(v: V) -> V {
    if let Some(x) = read(v) {
        let mut out = std::io::stdout().lock();
        if writeln!(out, "{}", x.render())
            .and_then(|_| out.flush())
            .is_ok()
        {
            return EMPTY;
        }
    }
    fault(5)
}

/// # Safety
/// Generated callers provide a live, initialized scratch area with at
/// least len values. No pointer to that area survives this call.
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jb_record(items: *const V, len: usize, variant: i64) -> V {
    // SAFETY: the compiler reserves enough slots for the largest constructor.
    let values = unsafe { std::slice::from_raw_parts(items, len) };
    let mut fields = Vec::new();
    if fields.try_reserve_exact(len).is_err() {
        return fault(7);
    }
    for v in values {
        let Some(field) = read(*v) else {
            return fault(9);
        };
        fields.push(field);
    }
    put(Data::Record(variant, fields.into()))
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_tag(v: V) -> V {
    if let Some(Data::Record(tag, _)) = read(v) {
        put(Data::Int(tag))
    } else {
        fault(9)
    }
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_field(v: V, index: V) -> V {
    if let Some(Data::Record(_, fields)) = read(v) {
        fields.get(index.n as usize).cloned().map_or(fault(9), put)
    } else {
        fault(9)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Data {
    fn duplicate(&self) -> Self {
        match self {
            Self::Text(s) => Self::Text(Rc::from(s.as_ref())),
            Self::Array(xs) => Self::Array(Rc::new(xs.iter().map(Self::duplicate).collect())),
            Self::Set(items) => Self::Set(Rc::new((**items).clone())),
            Self::Dictionary(d) => Self::Dictionary(Rc::new(
                d.iter().map(|(k, v)| (k.clone(), v.duplicate())).collect(),
            )),
            Self::Record(tag, xs) => Self::Record(*tag, xs.iter().map(Self::duplicate).collect()),
            _ => self.clone(),
        }
    }
}
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub extern "C" fn jb_duplicate(v: V) -> V {
    #[cfg(feature = "slot-metrics")]
    metrics::duplicate();
    read(v).map_or(fault(9), |x| put(x.duplicate()))
}
