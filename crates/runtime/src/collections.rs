use super::*;
use crate::standard::{Answer, BAD, RANGE, decode, ints, list, maybe};
use Data::{Array, Bool, Dictionary, Int, Text};
use jaba_catalog::Operation::{self, *};
use std::collections::BTreeSet;
pub(super) fn execute(op: Operation, args: &[Data]) -> Answer {
    match (op, args) {
        (DecodeParts, [Array(a), Array(b)]) => {
            let mut bytes = a.to_vec();
            bytes.extend_from_slice(b);
            decode(&bytes)
        }
        (Buffer, [Array(xs), Int(start), Int(count)]) => {
            if *start < 0 || *count < 0 || *start as usize > xs.len() {
                return Err(RANGE.into());
            }
            let view = &xs[*start as usize..];
            let end = view.len().min(*count as usize);
            if view[..end].iter().any(|x| !matches!(x, Int(0..=255))) {
                return Err("ناسم بايټ".into());
            }
            Ok(list(view[..end].iter().cloned()))
        }
        (DictNew, []) => Ok(Dictionary(Default::default())),
        (DictGet, [Dictionary(d), Text(k)]) => Ok(maybe(d.get(k).copied().map(Int))),
        (DictPut, [Dictionary(d), Text(k), Int(n)]) => {
            let mut m = d.as_ref().clone();
            m.insert(k.clone(), *n);
            Ok(Dictionary(m.into()))
        }
        (DictRemove, [Dictionary(d), Text(k)]) => {
            let mut m = d.as_ref().clone();
            m.remove(k);
            Ok(Dictionary(m.into()))
        }
        (DictKeys, [Dictionary(d)]) => Ok(list(d.keys().cloned().map(Text))),
        (Member, [Array(a), Int(x)]) => Ok(Bool(a.contains(&Int(*x)))),
        (Union | Intersect | Difference, [Array(a), Array(b)]) => {
            let left: BTreeSet<_> = ints(a)?.into_iter().collect();
            let right: BTreeSet<_> = ints(b)?.into_iter().collect();
            let combined = match op {
                Union => &left | &right,
                Intersect => &left & &right,
                _ => &left - &right,
            };
            Ok(list(combined.into_iter().map(Int)))
        }
        (Enqueue, [Array(xs), value, Int(n)]) => {
            if *n < 0 || xs.len() >= *n as usize {
                return Err("کتار ډک دے".into());
            }
            Ok(list(xs.iter().chain([value]).cloned()))
        }
        (First, [Array(xs)]) => Ok(maybe(xs.first().cloned())),
        (Last, [Array(xs)]) => Ok(maybe(xs.last().cloned())),
        (Dequeue | Pop | Priority, [Array(xs)]) => {
            if xs.is_empty() {
                return Ok(maybe(None));
            }
            let mut v = xs.to_vec();
            let i = match op {
                Dequeue => 0,
                Pop => v.len() - 1,
                _ => v
                    .iter()
                    .enumerate()
                    .max_by_key(|(_, x)| *x)
                    .map_or(0, |(i, _)| i),
            };
            v.remove(i);
            Ok(maybe(Some(Array(v.into()))))
        }
        (ArraySlice, [Array(xs), Int(i), Int(j)]) => {
            let view = xs.get(*i as usize..*j as usize).ok_or(RANGE)?;
            Ok(list(view.iter().cloned()))
        }
        (Take, [Array(xs), Int(n)]) if *n >= 0 => Ok(list(xs.iter().take(*n as usize).cloned())),
        (Reserve, [Array(xs), Int(count)]) => {
            if !(0..=1_000_000).contains(count) {
                return Err(RANGE.into());
            }
            let mut data = Vec::new();
            data.try_reserve(xs.len() + *count as usize)
                .map_err(|_| RANGE)?;
            data.extend_from_slice(xs);
            Ok(Array(data.into()))
        }
        (Insert, [Array(xs), Int(i), x]) => {
            let mut v = xs.to_vec();
            if *i < 0 || *i as usize > v.len() {
                return Err(RANGE.into());
            }
            v.insert(*i as usize, x.clone());
            Ok(Array(v.into()))
        }
        (Remove, [Array(xs), Int(i)]) => {
            let mut v = xs.to_vec();
            if *i < 0 || *i as usize >= v.len() {
                return Err(RANGE.into());
            }
            v.remove(*i as usize);
            Ok(Array(v.into()))
        }
        (BinarySearch, [Array(xs), key]) => {
            if !xs.is_sorted() {
                return Err("لړۍ په ترتيب نه ده".into());
            }
            let i = xs.partition_point(|x| x < key);
            Ok(maybe((xs.get(i) == Some(key)).then_some(Int(i as i64))))
        }
        (Enumerate, [Array(xs)]) => Ok(list(
            xs.iter()
                .enumerate()
                .flat_map(|(i, x)| [Int(i as i64), x.clone()]),
        )),
        (Zip, [Array(a), Array(b)]) => Ok(list(
            a.iter()
                .zip(b.iter())
                .flat_map(|(x, y)| [x.clone(), y.clone()]),
        )),
        (Flatten, [Array(a), Array(b)]) => Ok(list(a.iter().chain(b.iter()).cloned())),
        (Group, [Array(xs)]) => {
            let v = ints(xs)?;
            Ok(list(v.chunk_by(|a, b| a == b).flat_map(|group| {
                [Int(group[0]), Int(group.len() as i64)]
            })))
        }
        _ => Err(BAD.into()),
    }
}
