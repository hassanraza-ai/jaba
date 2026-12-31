//! Opt-in counts for the current thread. Normal archives have no counters.
use super::Data;
use std::{cell::Cell, io::Write, rc::Rc};

#[derive(Default)]
struct Counters {
    allocations: Cell<u64>,
    releases: Cell<u64>,
    drops: Cell<u64>,
    copies: Cell<u64>,
    duplicates: Cell<u64>,
    peak: Cell<usize>,
    peak_refs: Cell<usize>,
}

thread_local! {static COUNTS: Counters = Counters::default();}
fn bump(counter: &Cell<u64>) {
    counter.set(counter.get().saturating_add(1))
}
pub fn allocation(data: &Data, live: usize) {
    let refs = match data {
        Data::Array(x) => Rc::strong_count(x),
        Data::Record(_, x) => Rc::strong_count(x),
        Data::Set(x) => Rc::strong_count(x),
        Data::Dictionary(x) => Rc::strong_count(x),
        Data::Text(x) => Rc::strong_count(x),
        _ => 0,
    };
    COUNTS.with(|m| {
        bump(&m.allocations);
        m.peak.set(m.peak.get().max(live));
        m.peak_refs.set(m.peak_refs.get().max(refs));
    })
}
pub fn release() {
    COUNTS.with(|m| bump(&m.releases))
}
pub fn drop_call() {
    COUNTS.with(|m| bump(&m.drops))
}
pub fn copy() {
    COUNTS.with(|m| bump(&m.copies))
}
pub fn duplicate() {
    COUNTS.with(|m| bump(&m.duplicates))
}
pub fn report(live: usize) {
    if std::env::var_os("JABA_SLOT_METRICS").as_deref() != Some(std::ffi::OsStr::new("1")) {
        return;
    }
    COUNTS.with(|m| {
        let values = serde_json::json!({
            "allocations":m.allocations.get(), "releases":m.releases.get(),
            "drop_calls":m.drops.get(), "copy_calls":m.copies.get(),
            "duplicate_calls":m.duplicates.get(), "peak_live":m.peak.get(),
            "peak_refs_at_put":m.peak_refs.get(), "live":live
        });
        let _ = writeln!(std::io::stderr().lock(), "JABA_SLOT_METRICS {values}");
    });
}
