//! A bounded FIFO. Hold the queue mutex only for a single state transition.
//! In particular, a blocked sender never yields under this mutex.
use super::*;
#[derive(Default)]
struct Queue {
    items: VecDeque<i64>,
    closed: bool,
}
pub(super) struct Channel {
    capacity: usize,
    queue: Mutex<Queue>,
}

#[unsafe(no_mangle)]
pub extern "C" fn jb_channel(cap: V) -> V {
    if !(1..=65536).contains(&cap.n) {
        return fault(12);
    }
    resource(Resource::Channel(Arc::new(Channel {
        capacity: cap.n as usize,
        queue: Default::default(),
    })))
}
fn transfer(ch: V, value: Option<i64>, ms: i64) -> V {
    let Some(handle) = handle(ch) else {
        return fault(9);
    };
    let Resource::Channel(channel) = handle.as_ref() else {
        return fault(9);
    };
    if !(0..=60000).contains(&ms) {
        return outcome(Err("د مهلت حد 60000 دے".into()));
    }
    let until = Instant::now() + Duration::from_millis(ms as u64);
    loop {
        if cancelled() {
            return fault(11);
        }
        {
            let mut queue = channel.queue.lock().unwrap();
            if let Some(n) = value {
                if !queue.closed && queue.items.len() < channel.capacity {
                    queue.items.push_back(n);
                    return outcome(Ok(Data::Bool(true)));
                }
            } else if let Some(n) = queue.items.pop_front() {
                return outcome(Ok(Data::Int(n)));
            }
            if queue.closed {
                return outcome(Err("چينل بند دے".into()));
            }
        }
        if Instant::now() >= until {
            return outcome(Err("مهلت ختم شو".into()));
        }
        yield_task(true)
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_send(ch: V, value: V, ms: V) -> V {
    transfer(ch, Some(value.n), ms.n)
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_recv(ch: V, ms: V) -> V {
    transfer(ch, None, ms.n)
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_close(ch: V) -> V {
    let Some(handle) = handle(ch) else {
        return fault(9);
    };
    let Resource::Channel(channel) = handle.as_ref() else {
        return fault(9);
    };
    let mut queue = channel.queue.lock().unwrap();
    put(Data::Bool(!std::mem::replace(&mut queue.closed, true)))
}
