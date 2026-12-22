//! Threads for work that is made in order and used in order: how many a piece of work may use ([`default_threads`]), and a [`Lane`], which runs tasks on workers and gives
//! their results back **in the order the tasks were given**, whatever order they finished in.
//!
//! **What a lane promises**, each of which a test reads back:
//!
//! * **The results come in the order of the tasks**, so a caller that writes each result as it comes writes the same bytes at one worker as at thirty: the work of a task runs
//!   anywhere, and its place in the output is fixed by its place in the order.
//! * **A task that panics is an error and not a panic** ([`Failed`]): the worker catches it, the lane goes on, and the caller says in its own words what failed. A panic that crosses
//!   a joined thread is not an error a caller can handle, and the web build aborts on any panic, so nothing here relies on one.
//! * **The caller keeps the budget**: a task is given a *charge* (the bytes it holds while it is pending), the lane adds the charges of the tasks not yet taken
//!   ([`Lane::charged`]), and the caller, which knows its own budget, takes results (which gives their charge back) before it gives more work. The lane never waits for a charge
//!   itself, so no budget can make it wait on itself.
//! * **No thread is made that is not needed**: a worker is started when a task is given and more tasks wait than there are workers free to take them (never more than the count
//!   asked for). A worker is free from when it is started until it takes a task, and again in the hold of the lock that makes its result seen, so **the workers are never more than
//!   the most tasks that were in flight at once** (given and not yet made), whatever order the system runs the threads in (a worker that had made a result and not yet
//!   gone back to wait, or one the system had not yet started, was counted busy, and a caller that took one task at a time had three to eight workers under load). So a save of three
//!   parts makes three threads, not thirty-one (each thread of a process costs its stack and its allocator's arena, address space that a process under a limit does not have to
//!   spare). A thread that the system will not make is not an error: the task runs where it was given, on the caller's thread.
//! * **On the web nothing is spawned** (`target_arch = "wasm32"`): every task runs where it was given. So does a lane of no workers, which is the single-threaded path.

use std::collections::{BTreeMap, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::{Builder, Scope};

/// The most threads a count is held to.
pub const MAX_THREADS: usize = 64;

/// The name of the variable that says how many threads work may use: for tests and measurement, `1` being the single-threaded path.
pub const THREADS_VARIABLE: &str = "DIACRAFT_THREADS";
/// A task of a lane that did not give a result: it panicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failed;

type Task<'scope, T> = Box<dyn FnOnce() -> T + Send + 'scope>;

struct State<'scope, T> {
    /// Tasks given and not yet taken by a worker, with the number each was given.
    queue: VecDeque<(u64, Task<'scope, T>)>,
    /// Results made and not yet taken by the caller.
    done: BTreeMap<u64, Result<T, Failed>>,
    /// The charge of each task given and not yet taken by the caller, in the order given.
    charges: VecDeque<usize>,
    /// The number the next task is given, and the number of the next result the caller takes.
    given: u64,
    taken: u64,
    /// The sum of `charges`.
    charged: usize,
    /// Workers started, and workers that hold no task ([`Workers`]).
    workers: Workers,
    /// The system would not make another thread.
    no_more_threads: bool,
    /// The lane is closed: workers go when the queue is empty.
    closing: bool,
}
struct Shared<'scope, T> {
    work: Condvar,
    /// The caller waits here for a result.
    ready: Condvar,
}

impl<'scope, T> Shared<'scope, T> {
    fn lock(&self) -> MutexGuard<'_, State<'scope, T>> {
/// Runs the tasks given to it on worker threads and gives their results back in order. See the [module documentation](self); made by [`lane`].
struct Starter(#[cfg(test)] Option<Arc<dyn Fn(usize) + Send + Sync>>);

impl Starter {
    #[cfg(test)]
    fn start(&self, place: usize) {
        if let Some(hold) = &self.0 {
            hold(place);
        }
    }

    #[cfg(not(test))]
    fn start(&self, _place: usize) {}
}

/// A task of [`run_ordered`]: the closure, and the bytes it holds while it runs.
pub struct Ordered<'env, T> {
    pub charge: usize,
    pub task: Box<dyn FnOnce() -> T + Send + 'env>,
}


/// How many threads a piece of work may use when its caller has no count of its own: **`DIACRAFT_THREADS`** when it holds a whole number (held to 1 to [`MAX_THREADS`]), else the
/// cores the machine has less one (a core is left to the window), and at least one. On the web it is always 1.
pub fn default_threads() -> usize {
    if cfg!(target_arch = "wasm32") {
        return 1;
    }
    from_setting(std::env::var(THREADS_VARIABLE).ok().as_deref(), std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get))
}

/// The count that a setting of [`THREADS_VARIABLE`] and `cores` give: the setting when it is a whole number, held to 1 to [`MAX_THREADS`], else the cores less one. The renderer's count of
/// the threads of a frame is this one (`diacraft_render::threads_from`), as a save's and an open's are.
pub fn from_setting(setting: Option<&str>, cores: usize) -> usize {
    match setting.and_then(|text| text.trim().parse::<usize>().ok()) {
        Some(n) => n.clamp(1, MAX_THREADS),
        None => cores.saturating_sub(1).clamp(1, MAX_THREADS),
    }
}

/// The address-space limit of this process, in bytes: `None` when it has none, which is when a thread costs no more than its stack, or when the system does not say (only Linux does, in `/proc/self/limits`, and
/// only there is the arena of a thread a reserve of address space). Read once for a process (a frame asks for it every time it is drawn), as the renderer read it.
pub fn address_space_limit() -> Option<u64> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    static LIMIT: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    *LIMIT.get_or_init(|| std::fs::read_to_string("/proc/self/limits").ok().and_then(|text| limit_in(&text)))
}

/// The soft limit of address space that the text of `/proc/self/limits` says, in bytes: `None` for `unlimited`.
fn limit_in(limits: &str) -> Option<u64> {
    let line = limits.lines().find(|line| line.starts_with("Max address space"))?;
    let soft = line.trim_start_matches("Max address space").split_whitespace().next()?;
    soft.parse::<u64>().ok()
}

/// Runs `body` with a lane of at most `workers` threads. The threads are joined before this returns: a task that was given and not taken is run to its end, or dropped unrun when
/// it was still waiting for a worker and `body` is done (the caller took the results it wanted, or failed).
pub fn lane<'env, T, R>(workers: usize, body: impl for<'scope> FnOnce(&Lane<'scope, 'env, T>) -> R) -> R
where
    T: Send + 'env,
{
    lane_with(workers, Starter::default(), body)
}

/// [`lane`], with what each worker does as it starts.
fn lane_with<'env, T, R>(workers: usize, starter: Starter, body: impl for<'scope> FnOnce(&Lane<'scope, 'env, T>) -> R) -> R
impl<T> Shared<'_, T> {
    fn new() -> Self {
struct Closer<'scope, T>(Arc<Shared<'scope, T>>);
fn run<T>(task: Task<'_, T>) -> Result<T, Failed> {
    // A task owns what it works on and leaves nothing half made behind it when it panics: the lane reports it and goes on.
    catch_unwind(AssertUnwindSafe(task)).map_err(|_| Failed)
}

/// The loop of a worker, which was counted free when it was started.
fn work<T>(shared: &Shared<'_, T>) {
    let mut state = shared.lock();
    loop {
        if let Some((number, task)) = state.queue.pop_front() {
            // Busy from here until its result is made.
            state.workers.took();
            drop(state);
            let result = run(task);
            state = shared.lock();
            state.done.insert(number, result);
            // Free again in the hold of the lock that makes the result seen: a caller that takes it and gives another task finds this worker free, and starts no other for it.
            // The lock is held on to the next task or to the wait, so the worker is never between the two unseen.
            state.workers.made();
            shared.ready.notify_all();
        } else if state.closing {
            state.workers.went();
            return;
        } else {
            state = shared.work.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

    /// How many workers were started.
    #[cfg(test)]
    fn started(&self) -> usize {
        self.shared.lock().workers.started
    }

/// Runs `tasks` on at most `workers` threads and gives their results **in the order of the tasks**, whatever order they finished in; a task that panicked is [`Failed`] in its place.
/// The charges of the tasks in flight are held to `window` (a task charged more than `window` runs when no other is in flight), as the caller of a [`Lane`] does by hand.
pub fn run_ordered<'env, T: Send + 'env>(workers: usize, window: usize, tasks: Vec<Ordered<'env, T>>) -> Vec<Result<T, Failed>> {
    let count = tasks.len();
    lane(workers, |lane: &Lane<'_, '_, T>| {
        let mut out: Vec<Result<T, Failed>> = Vec::new();
        // A list that cannot be had is the caller's out of memory: the results that do not fit are not kept, and the count says so.
        if out.try_reserve_exact(count).is_err() {
            return out;
        }
        for Ordered { charge, task } in tasks {
            while lane.pending() > 0 && lane.charged().saturating_add(charge) > window {
                out.extend(lane.take());
            }
            lane.submit(charge, task);
        }
        while let Some(result) = lane.take() {
            out.push(result);
        }
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

        // The first task is let go only when a task behind it is dropped, and only the lane's close drops one unrun, so exactly one runs, whatever the schedule (
        // it was a sleep of 20 ms in each task, which a caller stalled for a second would have let all run).
    /// A gate a thread of a test waits at until the test opens it.
    struct Gate {
        open: Mutex<bool>,
        signal: Condvar,
    }

    impl Gate {
        fn new() -> Arc<Gate> {
        fn wait(&self) {
        fn open(&self) {
    struct OpenAll(Vec<Arc<Gate>>);
        // One task given and taken at a time: one worker, however many are allowed and in whatever order the system runs the threads. Before a change a worker that had
        // made its result and not yet gone back to wait was counted busy, and under load the next task started another (3 to 6 threads in 22 of 200 runs at load 50).
        let out = lane_with(31, Starter(Some(hold)), |lane: &Lane<'_, '_, u32>| {
    #[test]
}
