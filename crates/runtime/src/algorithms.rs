//! Higher-order algorithms call a checked Jaba function synchronously. Every
//! algorithm argument and result is a scalar. A bound callback also has a
//! borrowed prefix retained in the caller frame throughout the operation.
use super::*;
use crate::input::outcome;
use crate::standard::{ints, list};
use Data::{Array, Int};
use jaba_catalog::{ENTRIES, Operation::*};
type Callback = extern "C" fn(*mut V) -> V;
type Checked<T> = Result<T, V>;
struct Invocation<'a> {
    function: Callback,
    slots: &'a mut [V],
}
fn apply(f: &mut Invocation<'_>, x: i64, y: i64, boolean: bool) -> Checked<i64> {
    let start = f.slots.len() - 2;
    f.slots[start] = put(Int(x));
    f.slots[start + 1] = put(Int(y));
    let v = (f.function)(f.slots.as_mut_ptr());
    if v.tag == 6 {
        return Err(v);
    }
    if v.tag != if boolean { 2 } else { 1 } {
        jb_drop(v);
        return Err(fault(9));
    }
    Ok(v.n)
}
// A bounded stable merge works even if a user comparator is inconsistent.
fn ordered(f: &mut Invocation<'_>, mut v: Vec<i64>) -> Checked<Vec<i64>> {
    let mut scratch = v.clone();
    let mut width = 1;
    while width < v.len() {
        for (src, dst) in v.chunks(width * 2).zip(scratch.chunks_mut(width * 2)) {
            let (mut left, mut right) = src.split_at(width.min(src.len()));
            for item in dst {
                let take_right =
                    left.is_empty() || !right.is_empty() && apply(f, right[0], left[0], true)? != 0;
                let side = if take_right { &mut right } else { &mut left };
                *item = side[0];
                *side = &side[1..];
            }
        }
        std::mem::swap(&mut v, &mut scratch);
        width *= 2
    }
    Ok(v)
}
fn run(f: &mut Invocation<'_>, id: V, items: V, param: V) -> Checked<V> {
    let Some(spec) = ENTRIES.get(id.n as usize) else {
        return Err(fault(9));
    };
    if spec.op == Property {
        if !(1..=100000).contains(&param.n) {
            return Ok(outcome(Err("د ازموينو حد 100000".into())));
        }
        let mut rng = crate::standard::Sequence(items.n as u64);
        for i in 0..param.n {
            let sample = rng.below(20001) as i64 - 10000;
            if apply(f, sample, 0, true)? == 0 {
                return Ok(outcome(Err(format!(
                    "تخم {}، ازموينه {}، قيمت {sample}",
                    items.n,
                    i + 1
                ))));
            }
        }
        return Ok(outcome(Ok(Data::Bool(true))));
    }
    let Some(Array(xs)) = read(items) else {
        return Err(fault(9));
    };
    // TakeMap must not visit the tail, even to validate element types.
    let count = if spec.op == TakeMap {
        if param.n < 0 {
            return Ok(outcome(Err("شمېره منفي ده".into())));
        }
        xs.len().min(param.n as usize)
    } else {
        xs.len()
    };
    let values = ints(&xs[..count]).map_err(|_| fault(9))?;
    let mut result = vec![];
    match spec.op {
        Map | TakeMap => {
            for x in values {
                result.push(apply(f, x, 0, false)?)
            }
        }
        Filter | Partition => {
            let mut other = vec![];
            for x in values {
                if apply(f, x, 0, true)? != 0 {
                    result.push(x)
                } else if spec.op == Partition {
                    other.push(x)
                }
            }
            result.extend(other)
        }
        Fold => {
            let mut n = param.n;
            for x in values {
                n = apply(f, n, x, false)?
            }
            return Ok(put(Int(n)));
        }
        SortBy => result = ordered(f, values)?,
        _ => return Err(fault(9)),
    }
    let data = list(result.into_iter().map(Int));
    Ok(if spec.op == TakeMap {
        outcome(Ok(data))
    } else {
        put(data)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_apply(f: Callback, id: V, items: V, param: V) -> V {
    let mut call = Invocation {
        function: f,
        slots: &mut [EMPTY; 2],
    };
    run(&mut call, id, items, param).unwrap_or_else(|v| v)
}

/// Keep the environment alive for the entire synchronous operation, including
/// nested calls. Never hold a heap borrow while calling generated code.
#[unsafe(no_mangle)]
pub extern "C" fn jb_apply_bound(
    f: Callback,
    id: V,
    items: V,
    param: V,
    env: V,
    bound: usize,
) -> V {
    let Some(Data::Record(_, fields)) = read(env) else {
        return fault(9);
    };
    if fields.len() != bound {
        return fault(9);
    }
    let mut slots = Vec::new();
    if slots.try_reserve_exact(bound + 2).is_err() {
        return fault(7);
    }
    slots.extend(fields.iter().cloned().map(put));
    slots.extend([EMPTY; 2]);
    let mut call = Invocation {
        function: f,
        slots: &mut slots,
    };
    let result = run(&mut call, id, items, param).unwrap_or_else(|v| v);
    for value in &slots[..bound] {
        jb_drop(*value);
    }
    result
}
