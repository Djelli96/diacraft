//! The one thread a program's clipboard runs on, and the bounded waits for it.
//!
//! The thread opens the system's client when it is first asked for, tries again at most once a second while there is none, serves the requests for what the
//! program holds, and is asked one thing at a time. A caller waits a bounded time: when the answer does not come, further calls are refused at once until it
//! does, so that a clipboard that hangs costs one wait and not one for each key press. A client that panics is dropped and opened again. The reconnection with a
//! delay and the one-request-at-a-time worker follow VectorCraft's `apps/vectorcraft/src/clipboard.rs` (`Reopen`, `Loads`; MIT OR Apache-2.0,
//! `docs/provenance.md`).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use web_time::Instant;

use crate::{Backend, Capabilities, ClipboardError, Format, Item, MAX_OFFER_BYTES, Waker, Written};

/// How long a write may take on the service's thread, making its formats included.
pub const WRITE_BUDGET: Duration = Duration::from_secs(5);

/// How long a client may take to open: what the longest request may. The opener is not told by when, so a client bounds its own opening with this.
#[cfg_attr(not(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android", target_os = "emscripten")))), allow(dead_code))]
pub(crate) const OPEN_BUDGET: Duration = WRITE_BUDGET;

/// How long dropping a [`Service`] waits for its thread to hand over what it holds.
pub const CLOSE_WAIT: Duration = Duration::from_millis(1_000);

/// How long the client's close may take on the thread: less than [`CLOSE_WAIT`], so that a drop sees it end.
const CLOSE_BUDGET: Duration = Duration::from_millis(800);

/// The least time between two tries to open a client.
const RETRY: Duration = Duration::from_secs(1);

/// The longest a client serves before the thread looks for a request again, whether or not its waker was called.
const SERVE_SLICE: Duration = Duration::from_millis(500);

/// The most requests that may wait for the thread at once.
pub const MAX_PENDING: usize = 8;

/// A request started and not waited for ([`Service::start`]), polled for its answer. Dropping it leaves the request to run; [`Pending::cancel`] stops one that
/// has not begun.
pub struct Pending<T> {
    answered: mpsc::Receiver<Result<T, ClipboardError>>,
    cancelled: Arc<AtomicBool>,
    deadline: Option<Instant>,
    taken: bool,
}

impl<T> Pending<T> {
    /// The answer, once: `None` while the request waits or runs, and after the answer was given. It makes up no timeout of its own: how a request that runs ends is
    /// not known until it does.
    pub fn poll(&mut self) -> Option<Result<T, ClipboardError>> {
        if self.taken {
            return None;
        }
        let answer = match self.answered.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return None,
            // The thread dropped the request without an answer: the client broke while it ran, and was dropped, so nothing of it is claimed later.
            Err(TryRecvError::Disconnected) => Err(ClipboardError::Failed("the clipboard client broke while answering".to_owned())),
        };
        self.taken = true;
        Some(answer)
    }

    /// Gives up a request that has not begun: the client never sees it. One that runs, or has run, goes on.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    /// Whether the time the request was given has passed since it was started. The request may still run.
    pub fn overdue(&self) -> bool {
        self.deadline.is_some_and(|deadline| Instant::now() >= deadline)
    }
}

/// Says a request is answered when it is let go, an answer or none.
struct Told(Option<Box<dyn FnOnce() + Send>>);

impl Drop for Told {
    fn drop(&mut self) {
        if let Some(done) = self.0.take() {
            // A caller's word that panics is the caller's.
            let _ = catch_unwind(AssertUnwindSafe(done));
        }
    }
}

/// Opens a client of the system clipboard.
pub type Opener = Box<dyn FnMut() -> Result<Box<dyn Backend>, ClipboardError> + Send>;

/// One request: run it with the client, or with why there is none. It sends its own answer.
type Run = Box<dyn FnOnce(Result<&mut dyn Backend, ClipboardError>) + Send>;

struct Job {
    number: u64,
    run: Run,
}

/// What the caller's side and the thread share.
#[derive(Default)]
struct Shared {
    /// The number of the last request answered or given up by the thread.
    done: AtomicU64,
    /// What wakes the client while it serves.
    waker: Mutex<Option<Waker>>,
}

impl Shared {
    fn wake(&self) {
        let waker = self.waker.lock().unwrap_or_else(PoisonError::into_inner).clone();
        if let Some(wake) = waker {
            wake();
        }
    }

    fn set_waker(&self, waker: Option<Waker>) {
        *self.waker.lock().unwrap_or_else(PoisonError::into_inner) = waker;
    }
}

/// The clipboard of a program.
pub struct Service {
    /// `None` once the service is closing: the thread then ends.
    jobs: Option<mpsc::Sender<Job>>,
    shared: Arc<Shared>,
    /// The number of the last request made.
    asked: u64,
    /// The number of a request that was not answered in time; 0 for none.
    stuck: u64,
    /// Heard from when the thread has ended.
    ended: mpsc::Receiver<()>,
}

impl Service {
    /// A service whose client is made by `open`, on the service's thread, when first asked for.
    pub fn new(open: Opener) -> Result<Service, ClipboardError> {
        let (jobs, asked) = mpsc::channel();
        let (finished, ended) = mpsc::channel();
        let shared = Arc::new(Shared::default());
        let seen = Arc::clone(&shared);
        std::thread::Builder::new()
            .name("diacraft-clipboard".to_owned())
            .spawn(move || {
                work(asked, &seen, Link::new(open));
                // Nobody listens when the program gave up waiting.
                let _ = finished.send(());
            })
            .map_err(|e| ClipboardError::Failed(format!("no clipboard thread: {e}")))?;
        Ok(Service { jobs: Some(jobs), shared, asked: 0, stuck: 0, ended })
    }

    /// The client of this machine's clipboard.
    pub fn system() -> Result<Service, ClipboardError> {
        Service::new(Box::new(crate::system::open))
    }

    /// Runs `op` on the thread, within `budget` for the client, and waits at most `wait` for the answer.
    fn call<T: Send + 'static>(
        &mut self,
        wait: Duration,
        budget: Duration,
        op: impl FnOnce(&mut dyn Backend, Instant) -> Result<T, ClipboardError> + Send + 'static,
    ) -> Result<T, ClipboardError> {
        if self.stuck > self.shared.done.load(Ordering::SeqCst) {
            return Err(ClipboardError::Busy);
        }
        let Some(jobs) = &self.jobs else { return Err(ClipboardError::Closed) };
        let (answer, answered) = mpsc::sync_channel(1);
        let deadline = Instant::now().checked_add(budget).ok_or(ClipboardError::Timeout)?;
        let run: Run = Box::new(move |client| {
            let result = client.and_then(|client| op(client, deadline));
            // Nobody listens when the caller gave up.
            let _ = answer.send(result);
        });
        self.asked = self.asked.saturating_add(1);
        jobs.send(Job { number: self.asked, run }).map_err(|_| ClipboardError::Closed)?;
        self.shared.wake();
        match answered.recv_timeout(wait) {
            Ok(result) => result,
            Err(RecvTimeoutError::Timeout) => {
                self.stuck = self.asked;
                Err(ClipboardError::Timeout)
            }
            Err(RecvTimeoutError::Disconnected) => Err(ClipboardError::Failed("the clipboard client broke while answering".to_owned())),
        }
    }

    /// Starts `op` on the service's thread and returns at once: it runs in its turn, after every request made before it, within `budget` from when it begins.
    /// `done` is called once the answer can be had ([`Pending::poll`]), and also when there will be none. At most [`MAX_PENDING`] requests wait at once; more
    /// are refused as [`ClipboardError::Busy`], and nothing of a refused request ever reaches the client.
    pub fn start<T: Send + 'static>(
        &mut self,
        budget: Duration,
        done: Box<dyn FnOnce() + Send>,
        op: impl FnOnce(&mut dyn Backend, Instant) -> Result<T, ClipboardError> + Send + 'static,
    ) -> Result<Pending<T>, ClipboardError> {
        let Some(jobs) = &self.jobs else { return Err(ClipboardError::Closed) };
        if self.asked.saturating_sub(self.shared.done.load(Ordering::SeqCst)) >= u64::try_from(MAX_PENDING).unwrap_or(u64::MAX) {
            return Err(ClipboardError::Busy);
        }
        let (answer, answered) = mpsc::sync_channel(1);
        let cancelled = Arc::new(AtomicBool::new(false));
        let given_up = Arc::clone(&cancelled);
        let told = Told(Some(done));
        let run: Run = Box::new(move |client| {
            // `told` is let go after the answer is sent, or when the request is dropped without one.
            let _told = told;
            let result = if given_up.load(Ordering::SeqCst) {
                Err(ClipboardError::Failed("the request was given up before it began".to_owned()))
            } else {
                let deadline = Instant::now().checked_add(budget).ok_or(ClipboardError::Timeout);
                client.and_then(|client| op(client, deadline?))
            };
            // Nobody listens when the caller gave up.
            let _ = answer.send(result);
        });
        self.asked = self.asked.saturating_add(1);
        jobs.send(Job { number: self.asked, run }).map_err(|_| ClipboardError::Closed)?;
        self.shared.wake();
        Ok(Pending { answered, cancelled, deadline: Instant::now().checked_add(budget), taken: false })
    }

    /// Puts `item` on the clipboard and waits at most `wait` to hear what it did. A write that is not answered in time is still made, within [`WRITE_BUDGET`].
    pub fn put(&mut self, item: Item, wait: Duration) -> Result<Written, ClipboardError> {
        if item.is_empty() {
            return Err(ClipboardError::Unsupported("an item with no format".to_owned()));
        }
        self.call(wait, WRITE_BUDGET, move |client, deadline| client.write(item, deadline))
    }

    /// The names of the formats the clipboard holds.
    pub fn formats(&mut self, wait: Duration) -> Result<Vec<String>, ClipboardError> {
        self.call(wait, wait, |client, deadline| {
            let mut names = client.formats(deadline)?;
            names.truncate(crate::MAX_LISTED_FORMATS);
            Ok(names)
        })
    }

    /// The data of `format`, at most `cap` bytes (and never more than a format may be); `None` when the clipboard does not hold it.
    pub fn read(&mut self, format: Format, cap: usize, wait: Duration) -> Result<Option<Vec<u8>>, ClipboardError> {
        let cap = cap.min(MAX_OFFER_BYTES);
        self.call(wait, wait, move |client, deadline| match client.read(&format, cap, deadline)? {
            Some(data) if data.len() > cap => Err(ClipboardError::TooLarge { limit: cap }),
            data => Ok(data),
        })
    }

    /// Whether what this program wrote last is still on the clipboard.
    pub fn owns(&mut self, wait: Duration) -> Result<bool, ClipboardError> {
        self.call(wait, wait, |client, deadline| client.owns(deadline))
    }

    /// What the system's client can do.
    pub fn capabilities(&mut self, wait: Duration) -> Result<Capabilities, ClipboardError> {
        self.call(wait, wait, |client, _| Ok(client.capabilities()))
    }

    /// Ends the service, waiting at most `wait` for the client to hand over what it holds. `false` when it was still busy.
    pub fn close(mut self, wait: Duration) -> bool {
        self.end(wait)
    }

    /// Lets the thread end and waits at most `wait` for it. `false` when it had not ended.
    fn end(&mut self, wait: Duration) -> bool {
        if self.jobs.take().is_none() {
            return true;
        }
        self.shared.wake();
        !matches!(self.ended.recv_timeout(wait), Err(RecvTimeoutError::Timeout))
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        // A client that is still busy keeps its thread, which ends with the program.
        let _ = self.end(CLOSE_WAIT);
    }
}

/// The thread's client, and the failure to open one.
struct Link {
    open: Opener,
    client: Option<Box<dyn Backend>>,
    /// When the last try to open failed, and why.
    failed: Option<(Instant, ClipboardError)>,
    /// Whether the last outage was logged.
    logged: bool,
}

impl Link {
    fn new(open: Opener) -> Link {
        Link { open, client: None, failed: None, logged: false }
    }

    fn serving(&self) -> bool {
        self.client.as_ref().is_some_and(|client| client.needs_serving())
    }

    /// Drops the client, which the next request opens again.
    fn drop_client(&mut self, shared: &Shared) {
        shared.set_waker(None);
        let old = self.client.take();
        // A broken client may break again while it is dropped.
        let _ = catch_unwind(AssertUnwindSafe(move || drop(old)));
    }

    /// The client, opened if there is none and the last failure is old enough.
    fn client(&mut self, shared: &Shared) -> Result<&mut dyn Backend, ClipboardError> {
        if self.client.is_none() {
            if let Some((at, why)) = &self.failed
                && at.elapsed() < RETRY
            {
                return Err(why.clone());
            }
            let open = &mut self.open;
            let opened =
                catch_unwind(AssertUnwindSafe(open)).unwrap_or_else(|_| Err(ClipboardError::Failed("opening the clipboard broke".to_owned())));
            match opened {
                Ok(client) => {
                    if std::mem::take(&mut self.logged) {
                        log::info!("the system clipboard is available again: {}", client.capabilities().name);
                    } else {
                        log::debug!("system clipboard: {}", client.capabilities().name);
                    }
                    shared.set_waker(client.waker());
                    self.failed = None;
                    self.client = Some(client);
                }
                Err(why) => {
                    if !std::mem::replace(&mut self.logged, true) {
                        log::warn!("the system clipboard is unavailable: {why}");
                    }
                    self.failed = Some((Instant::now(), why.clone()));
                    return Err(why);
                }
            }
        }
        match self.client.as_mut() {
            Some(client) => Ok(client.as_mut()),
            None => Err(ClipboardError::Failed("no clipboard client".to_owned())),
        }
    }

    fn run(&mut self, job: Job, shared: &Shared) {
        let Job { number, run } = job;
        let broke = catch_unwind(AssertUnwindSafe(|| run(self.client(shared)))).is_err();
        if broke {
            log::error!("the system clipboard client broke");
            self.drop_client(shared);
        }
        shared.done.store(number, Ordering::SeqCst);
    }

    fn serve(&mut self, shared: &Shared) {
        let Some(client) = self.client.as_mut() else { return };
        let until = Instant::now() + SERVE_SLICE;
        let served = catch_unwind(AssertUnwindSafe(|| client.serve(until)));
        match served {
            Ok(Ok(())) => {}
            Ok(Err(why)) => {
                log::warn!("the system clipboard stopped serving: {why}");
                self.drop_client(shared);
            }
            Err(_) => {
                log::error!("the system clipboard client broke while serving");
                self.drop_client(shared);
            }
        }
    }

    fn close(&mut self, shared: &Shared) {
        shared.set_waker(None);
        let Some(client) = self.client.as_mut() else { return };
        let deadline = Instant::now() + CLOSE_BUDGET;
        let closed = catch_unwind(AssertUnwindSafe(|| client.close(deadline)));
        if let Ok(Err(why)) = closed {
            log::warn!("the clipboard was not handed over: {why}");
        }
    }
}

/// The thread: requests in turn, and the serving of what the program holds between them, until the service goes.
fn work(jobs: mpsc::Receiver<Job>, shared: &Shared, mut link: Link) {
    loop {
        let job = if link.serving() {
            match jobs.try_recv() {
                Ok(job) => job,
                Err(TryRecvError::Empty) => {
                    link.serve(shared);
                    continue;
                }
                Err(TryRecvError::Disconnected) => break,
            }
        } else {
            match jobs.recv() {
                Ok(job) => job,
                Err(_) => break,
            }
        };
        link.run(job, shared);
    }
    link.close(shared);
}
