//! The counter is shared. Its unique, non-sendable guard belongs to the
//! protected lexical scope, and the last local slot runs its destructor.
use super::*;
use std::{
    cell::Cell,
    sync::atomic::{
        AtomicI64,
        Ordering::{Acquire, Release},
    },
};
thread_local! {static HELD:Cell<bool>=const{Cell::new(false)};}
pub(super) fn held() -> bool {
    HELD.get()
}

pub(super) struct Counter {
    locked: AtomicBool,
    value: AtomicI64,
}
pub(super) struct Lease {
    counter: Arc<Counter>,
    active: Cell<bool>,
}
impl Lease {
    fn release(&self) {
        if self.active.replace(false) {
            HELD.set(false);
            self.counter.locked.store(false, Release)
        }
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        self.release()
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_lock(n: V) -> V {
    resource(Resource::Counter(Arc::new(Counter {
        locked: AtomicBool::new(false),
        value: AtomicI64::new(n.n),
    })))
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_guard(lock: V) -> V {
    let Some(handle) = handle(lock) else {
        return fault(9);
    };
    let Resource::Counter(counter) = handle.as_ref() else {
        return fault(9);
    };
    if held() {
        return fault(9);
    }
    loop {
        if cancelled() {
            return fault(11);
        }
        if counter
            .locked
            .compare_exchange(false, true, Acquire, Relaxed)
            .is_ok()
        {
            break;
        }
        yield_task(true)
    }
    HELD.set(true);
    resource(Resource::Guard(Lease {
        counter: counter.clone(),
        active: Cell::new(true),
    }))
}
fn guarded(guard: V, f: impl FnOnce(&Lease) -> V) -> V {
    let Some(handle) = handle(guard) else {
        return fault(9);
    };
    let Resource::Guard(lease) = handle.as_ref() else {
        return fault(9);
    };
    if !lease.active.get() {
        return fault(9);
    }
    f(lease)
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_locked_read(guard: V) -> V {
    guarded(guard, |g| put(Data::Int(g.counter.value.load(Relaxed))))
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_locked_write(guard: V, n: V) -> V {
    guarded(guard, |g| {
        g.counter.value.store(n.n, Relaxed);
        EMPTY
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_unlock(guard: V) -> V {
    guarded(guard, |g| {
        g.release();
        EMPTY
    })
}
