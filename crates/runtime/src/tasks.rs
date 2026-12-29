//! Structured tasks. Jobs cross threads as owned values. Once started, each
//! coroutine stays on one worker and borrows only that worker's heap slots.
use super::*;
mod channel;
mod locks;
pub(super) fn running() -> bool {
    CURRENT.with_borrow(Option::is_some)
}
use crate::input::outcome;
use corosensei::{Coroutine, CoroutineResult, Yielder, stack::DefaultStack};
use std::{
    cmp::Ordering,
    collections::VecDeque,
    ffi::c_void,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
        mpsc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
type FnPtr = extern "C" fn(*mut V) -> V;
type Run = extern "C" fn(FnPtr, *mut V) -> V;
type Switch = extern "C" fn(*mut c_void) -> *mut c_void;
type Reply = Result<i64, String>;

#[derive(Clone)]
pub(super) struct Handle(Rc<Resource>);
impl std::fmt::Debug for Handle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<handle>")
    }
}
impl PartialEq for Handle {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for Handle {}
impl PartialOrd for Handle {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Handle {
    fn cmp(&self, other: &Self) -> Ordering {
        Rc::as_ptr(&self.0).cmp(&Rc::as_ptr(&other.0))
    }
}

enum Resource {
    Counter(Arc<locks::Counter>),
    Guard(locks::Lease),
    Channel(Arc<channel::Channel>),
    Job(Arc<State>),
    Group(Group),
}
fn resource(kind: Resource) -> V {
    put(Data::Resource(Handle(Rc::new(kind))))
}
fn handle(v: V) -> Option<Rc<Resource>> {
    if let Some(Data::Resource(Handle(r))) = read(v) {
        Some(r)
    } else {
        None
    }
}
enum Wire {
    Counter(Arc<locks::Counter>),
    Channel(Arc<channel::Channel>),
    Scalar(V),
    Text(String),
    Array(Vec<Wire>),
}
impl Wire {
    fn copy(v: &Data) -> Option<Self> {
        Some(match v {
            Data::Resource(r) => match r.0.as_ref() {
                Resource::Counter(c) => Self::Counter(c.clone()),
                Resource::Channel(ch) => Self::Channel(ch.clone()),
                _ => return None,
            },
            Data::Text(s) => Self::Text(s.to_string()),
            Data::Array(xs) => Self::Array(xs.iter().map(Self::copy).collect::<Option<_>>()?),
            Data::Int(_) | Data::Bool(_) | Data::Decimal(_) | Data::Char(_) => {
                Self::Scalar(put(v.clone()))
            }
            _ => return None,
        })
    }
    fn into_data(self) -> Option<Data> {
        Some(match self {
            Self::Counter(c) => Data::Resource(Handle(Rc::new(Resource::Counter(c)))),
            Self::Channel(ch) => Data::Resource(Handle(Rc::new(Resource::Channel(ch)))),
            Self::Text(s) => Data::Text(s.into()),
            Self::Array(xs) => Data::Array(Rc::new(
                xs.into_iter().map(Self::into_data).collect::<Option<_>>()?,
            )),
            Self::Scalar(x) => read(x)?,
        })
    }
}
#[derive(Default)]
struct State {
    cancelled: AtomicBool,
    result: Mutex<Option<Reply>>,
}
impl State {
    fn finish(&self, r: Reply) {
        *self.result.lock().unwrap() = Some(r)
    }
    fn done(&self) -> bool {
        self.result.lock().unwrap().is_some()
    }
}
struct Job {
    state: Arc<State>,
    f: FnPtr,
    run: Run,
    switch: Switch,
    params: Vec<Option<Wire>>,
    pool: Arc<Pool>,
}
struct Pool {
    senders: Vec<mpsc::Sender<Option<Job>>>,
    next: AtomicUsize,
    active: AtomicUsize,
}
struct Group {
    pool: Arc<Pool>,
    workers: Vec<JoinHandle<()>>,
    children: RefCell<Vec<Arc<State>>>,
}
impl Group {
    fn start() -> std::io::Result<Self> {
        let mut workers = vec![];
        let shared = CURRENT.with_borrow(|v| v.as_ref().map(|r| r.pool.clone()));
        let pool = if let Some(pool) = shared {
            pool
        } else {
            let count = std::env::var("JABA_WORKERS")
                .ok()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or_else(|| thread::available_parallelism().map_or(1, usize::from))
                .clamp(1, 16);
            let mut senders = vec![];
            for i in 1..=count {
                let (send, recv) = mpsc::channel();
                workers.push(
                    thread::Builder::new()
                        .name(format!("jaba-{i}"))
                        .spawn(move || worker(i, recv))?,
                );
                senders.push(send)
            }
            Arc::new(Pool {
                senders,
                next: AtomicUsize::new(0),
                active: AtomicUsize::new(0),
            })
        };
        Ok(Self {
            pool,
            workers,
            children: RefCell::new(vec![]),
        })
    }
}
impl Drop for Group {
    fn drop(&mut self) {
        if self.workers.is_empty() {
            return;
        }
        for tx in &self.pool.senders {
            let _ = tx.send(None);
        }
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}
struct Current {
    suspend: *const Yielder<(), bool>,
    switch: Switch,
    state: Arc<State>,
    pool: Arc<Pool>,
    ticks: usize,
    worker: usize,
}
thread_local! {
    static CURRENT:RefCell<Option<Current>>=const{RefCell::new(None)};
}
pub(super) fn cancelled() -> bool {
    CURRENT.with_borrow(|v| v.as_ref().is_some_and(|r| r.state.cancelled.load(Relaxed)))
}
pub(super) fn yield_task(blocked: bool) {
    let Some(task) = CURRENT.take() else {
        if blocked {
            thread::sleep(Duration::from_micros(300))
        } else {
            thread::yield_now()
        }
        return;
    };
    let context = (task.switch)(std::ptr::null_mut());
    // SAFETY: worker installs this pointer from the active coroutine's
    // Yielder before invoking generated code. It never migrates, never
    // suspends with a TLS borrow, and runs to completion before stack drop.
    unsafe { (*task.suspend).suspend(blocked) }
    (task.switch)(context);
    CURRENT.set(Some(task))
}
fn execute(job: Job, worker: usize, y: &Yielder<(), bool>) {
    let Job {
        state,
        f,
        run,
        switch,
        params,
        pool,
    } = job;
    CURRENT.set(Some(Current {
        suspend: y,
        switch,
        state: state.clone(),
        pool: pool.clone(),
        ticks: 0,
        worker,
    }));
    let mut args = params
        .into_iter()
        .map(|arg| match arg {
            None => V { tag: -1, n: 0 },
            Some(value) => value.into_data().map_or(fault(9), put),
        })
        .collect::<Vec<_>>();
    let value = if cancelled() {
        fault(11)
    } else {
        run(f, args.as_mut_ptr())
    };
    for arg in args {
        jb_drop(arg)
    }
    let result = match value {
        V { tag: 1, n } => Ok(n),
        V { tag: 6, n: 11 } => Err("کار لغوه شو".into()),
        V { tag: 6, n } => Err(format!("د کار غلطي J{}", 5000 + n)),
        _ => Err("ناسمه نتيجه".into()),
    };
    jb_drop(value);
    CURRENT.set(None);
    pool.active.fetch_sub(1, Relaxed);
    state.finish(result);
}
type Fiber = Coroutine<(), bool, ()>;
fn worker(index: usize, rx: mpsc::Receiver<Option<Job>>) {
    let mut queue: VecDeque<(Instant, Fiber)> = VecDeque::new();
    loop {
        // Drain a bounded number before resuming existing work.
        for _ in 0..8 {
            let next = if queue.is_empty() {
                rx.recv().ok()
            } else {
                rx.try_recv().ok()
            };
            match next {
                Some(Some(job)) => {
                    let Ok(stack) = DefaultStack::new(4 * 1024 * 1024) else {
                        job.pool.active.fetch_sub(1, Relaxed);
                        job.state.finish(Err("حافظه کمه ده".into()));
                        continue;
                    };
                    queue.push_back((
                        Instant::now(),
                        Coroutine::with_stack(stack, move |y, ()| execute(job, index, y)),
                    ))
                }
                Some(None) => return,
                None if queue.is_empty() => return,
                None => break,
            }
        }
        let now = Instant::now();
        if let Some(i) = queue.iter().position(|(due, _)| *due <= now) {
            let (_, mut fiber) = queue.remove(i).unwrap();
            if let CoroutineResult::Yield(blocked) = fiber.resume(()) {
                let delay = if blocked {
                    Duration::from_micros(300)
                } else {
                    Duration::ZERO
                };
                queue.push_back((now + delay, fiber))
            }
        } else {
            thread::sleep(Duration::from_micros(150))
        }
    }
}
/// # Safety
/// The compiler supplies a writable per-call group slot, immutable argument
/// storage and static function pointers valid until all descendants join.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jb_spawn(
    group: *mut V,
    f: FnPtr,
    run: Run,
    switch: Switch,
    args: *const V,
    count: usize,
) -> V {
    // SAFETY: generated C keeps the local slot distinct from argument storage.
    let (group, args) = unsafe { (&mut *group, std::slice::from_raw_parts(args, count)) };
    if cancelled() {
        return fault(11);
    }
    if group.tag == 0 {
        let Ok(new) = Group::start() else {
            return fault(10);
        };
        *group = resource(Resource::Group(new))
    }
    let Some(parent) = handle(*group) else {
        return fault(9);
    };
    let Resource::Group(g) = parent.as_ref() else {
        return fault(9);
    };
    let mut params = Vec::with_capacity(count);
    for &v in args {
        if v.tag < 0 {
            params.push(None)
        } else if let Some(data) = read(v).as_ref().and_then(Wire::copy) {
            params.push(Some(data))
        } else {
            return fault(9);
        }
    }
    let pool = &g.pool;
    if pool
        .active
        .fetch_update(Relaxed, Relaxed, |n| (n < 1024).then_some(n + 1))
        .is_err()
    {
        return fault(10);
    }
    let state = Arc::new(State::default());
    let idx = pool.next.fetch_add(1, Relaxed) % pool.senders.len();
    if pool.senders[idx]
        .send(Some(Job {
            f,
            run,
            switch,
            params,
            state: state.clone(),
            pool: pool.clone(),
        }))
        .is_err()
    {
        pool.active.fetch_sub(1, Relaxed);
        return fault(10);
    }
    let mut children = g.children.borrow_mut();
    if children.len() >= 256 {
        children.retain(|child| !child.done())
    }
    children.push(state.clone());
    resource(Resource::Job(state))
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_group_end(group: V) {
    let Some(parent) = handle(group) else { return };
    if let Resource::Group(g) = parent.as_ref() {
        let children = g.children.take();
        for task in &children {
            task.cancelled.store(true, Relaxed)
        }
        for task in children {
            while !task.done() {
                yield_task(true)
            }
        }
    }
    jb_drop(group);
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_point() -> i32 {
    if cancelled() {
        return 1;
    }
    let switch = CURRENT.with_borrow_mut(|task| {
        task.as_mut().is_some_and(|r| {
            r.ticks = r.ticks.wrapping_add(1);
            r.ticks % 256 == 0
        })
    });
    if switch && !locks::held() {
        yield_task(false)
    }
    i32::from(cancelled())
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_cancel(v: V) -> V {
    let Some(task) = handle(v) else {
        return fault(9);
    };
    let Resource::Job(state) = task.as_ref() else {
        return fault(9);
    };
    put(Data::Bool(
        !state.done() && !state.cancelled.swap(true, Relaxed),
    ))
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_await(v: V, ms: V) -> V {
    let Some(task) = handle(v) else {
        return fault(9);
    };
    let Resource::Job(state) = task.as_ref() else {
        return fault(9);
    };
    let start = Instant::now();
    loop {
        if cancelled() {
            return fault(11);
        }
        if let Some(result) = state.result.lock().unwrap().as_ref() {
            return outcome(result.clone().map(Data::Int));
        }
        if ms.n < -1 || ms.n >= 0 && start.elapsed() >= Duration::from_millis(ms.n as u64) {
            state.cancelled.store(true, Relaxed);
            return outcome(Err("مهلت ختم شو".into()));
        }
        yield_task(true)
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_pause(ms: V) -> V {
    if !(0..=60_000).contains(&ms.n) {
        return fault(10);
    }
    let until = Instant::now() + Duration::from_millis(ms.n as u64);
    loop {
        if cancelled() {
            return fault(11);
        }
        yield_task(ms.n > 0);
        if Instant::now() >= until {
            return EMPTY;
        }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn jb_worker() -> V {
    put(Data::Int(
        CURRENT.with_borrow(|r| r.as_ref().map_or(0, |t| t.worker as i64)),
    ))
}
