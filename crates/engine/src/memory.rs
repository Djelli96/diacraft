//! The memory the process holds that a read of a file must leave room for (for the reads in flight).
//!
//! **The budget of a read is the process's, not a session's.** `diacraft_vsdx::Limits::max_memory` is what one read may use at the most, 2.6 GB of the 3.07 GB that an address-space limit
//! of `ulimit -v 3000000` leaves. A drawing that is open, a stencil that is open, and a second drawing read beside them are in one process, whatever session holds each: the window
//! reads a file in a session of its own while its own session holds the drawing, the window draws the tiles of a stencil from a session it keeps for the purpose, and the command
//! line reads a file three times. So **what is held is counted in one place for the process**, and every read is given what is left of the budget.
//!
//! **How to hold.** A holder makes a [`Hold`] for the bytes it keeps, **as long as it keeps them**: the hold adds its bytes to the process's total and gives them back when it is dropped (and
//! on an unwind: a panic in a thread gives them back too). [`Hold::set`] changes the figure when the holder grows or shrinks. The open drawing's file and model ([`crate::file::OpenFile`]),
//! each open stencil ([`crate::stencil::OpenedStencil`]) and a caller that keeps a model beside a session (the command line's round trip) make one; so does the document-and-history count of
//! a session ([`crate::Session`]). [`held`] is the total, [`reserve_read`] what a read takes, and [`crate::Session::held_memory`] what a session says of its own beside the total.
//!
//! **How to read: a reservation.** A read that is running holds the memory it uses before it has a model to count, so **a read takes a [`Reservation`] before it parses** (`reserve_read`): all of
//! what is left of the budget, in one step that no other thread can take a share of, so that two reads that are running at the same moment never have the same room. The reader is given that
//! figure as the memory it may use ([`Reservation::limits`]), and the reservation is a [`Hold`] on the process's total like any other: **a second read that is made while the first is
//! running finds nothing left, waits for it where it may, and is refused in words where it may not or the wait ends** and not aborted (it was given the whole budget too, and two reads of 80,000 shapes were a process of 3.3 GB). The real figure replaces the
//! reservation when the read ends: whoever keeps the model makes its own [`Hold`] first, and **drops the reservation after** (a moment that is counted twice is safe, one that is counted
//! not at all is not), and a read that fails, panics or is cancelled drops it where it stands. A reservation that is taken after the file is loaded, and not before, holds nothing while a disk
//! that does not answer is waited for (a hung read thread would otherwise hold the budget and refuse every file after it).
//!
//! **A read that finds the budget held by a read that is running waits for it** ([`reserve_read_waiting`], up to [`read_wait`]): the window's next Open after a Cancel, while the cancelled thread
//! still parses, is read when that ends, against what it left, and is refused in words only if the two do not fit together. **While a read holds the budget the waiter takes no part of what
//! is free** (a drawing that was closed gives some back, and a read that took it would be given too little): it takes what there is only when no read holds the budget, or when its wait is over.
//! Room that drawings and stencils hold is not waited for.
//!
//! **A read that must not wait is given a slice** ([`reserve_read_brief`]): `stencil.open` runs on the window's own thread, and a wait there would freeze the window. While a read holds the
//! budget it takes [`SLICE_BYTES`] beside it (one slice at a time, outside what the budget counts: it is a part of the 0.47 GB that the budget leaves for what no price counts), which is room
//! for the file, the package and the model of a stencil of some thousands of masters; a stencil past it is refused in words, as it is where no room is left.
//!
//! **A reservation is not in [`held`].** The edit guard of a session takes [`held`] less its own from the room of its model (`Session::edit_if`), and a reservation is all that is left
//! of the budget: it counts for the reads ([`Reservation::beside`], [`read_limits`], the total of the ledger) and not for an edit, whose room is as it was before reads held anything.
//!
//! **One budget for the program, one for each test session.** The ledger above is the process's ([`Budget::process`]), and a [`crate::Session`] made with [`crate::Session::new`] (the window's,
//! the command line's, the MCP server's, every scratch session of the program) is on it, as it always was: the figures, the caps and the words of a refusal are the process's.
//! A session owns the handle of the budget it is on ([`crate::Session::budget`]): a test that must not charge, or be charged by, the other tests of its process makes one with
//! `Session::isolated` (a budget of its own, `Budget::private`, which the `test-support` feature gives) or [`crate::Session::with_budget`] (a budget it shares with the
//! sessions it makes beside it, `session.budget().clone()`). **A command runs on its session's budget**: the session makes it the thread's *current* budget while the command runs
//! ([`Budget::enter`]), and the free functions of this module ([`held`], [`reserve_read`], [`Hold::new`] and the rest) are the current budget's, or the process's where nothing is entered.
//! So the helpers deep in a command (a paste that reads a fragment, the check of a save) charge the budget of the session that runs them, and take no signature for it.
//!
//! **What a figure is.** The bytes the reader *charged* for the model (`Stats::memory_bytes`: the price, not the resident memory) and the file's bytes. A holder that cannot say gives what it
//! can: a figure too low lets a read through that may not fit, one too high refuses a file that would.

use std::cell::RefCell;
use std::marker::PhantomData;
use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use web_time::Instant;

/// How long a read that finds the budget held by a read that is running waits for it, unless the caller sets another ([`set_read_wait`]): the longest a parse is let to run
/// (`diacraft_vsdx::timing`'s cases end in seconds), and more than the window's own progress card is willing to show.
pub const READ_WAIT: Duration = Duration::from_secs(30);

/// [`read_wait`], in milliseconds.
static READ_WAIT_MS: AtomicU64 = AtomicU64::new(30_000);

/// How long a read waits for the read that holds the budget: [`READ_WAIT`] unless it was set ([`set_read_wait`]).
#[must_use]
pub fn read_wait() -> Duration {
    Duration::from_millis(READ_WAIT_MS.load(Ordering::Relaxed))
}

/// Sets how long a read waits for the read that holds the budget, for the whole process (a test that holds a reservation on purpose, in the thread that then reads, sets none).
pub fn set_read_wait(wait: Duration) {
    READ_WAIT_MS.store(u64::try_from(wait.as_millis()).unwrap_or(u64::MAX), Ordering::Relaxed);
}

/// How often a reader that waits looks again at the ledger if nothing woke it: a wake that came before the wait began is not lost for longer than this.
const POLL: Duration = Duration::from_millis(20);

/// What a test runs at the moment a read's room is given back ([`when_room_given_back`]).
type Probe = Box<dyn FnMut()>;

thread_local! {
    /// A test's look at the moment a read's room is given back, in this thread: never set outside a test.
    static GIVEN_BACK: std::cell::Cell<Option<Probe>> = const { std::cell::Cell::new(None) };
}

/// Runs `run` with `probe` called **in this thread at the moment a read's room is given back** (the reservation of a read, or its slice, dropped and the readers that wait for it woken),
/// so that a test can look at what the thread still holds when the next read may begin to load its file: the file's bytes must be gone by then, on every way out, or two files are in
/// memory at once on a loaded machine, and a test can stand for that machine by pausing there. Test support: it is `#[doc(hidden)]`, nothing in the engine sets it,
/// and it works in the calling thread only. A probe that gives back a room of its own is not called again for it.
#[doc(hidden)]
pub fn when_room_given_back<R>(probe: impl FnMut() + 'static, run: impl FnOnce() -> R) -> R {
    struct Reset(Option<Probe>);
    impl Drop for Reset {
        fn drop(&mut self) {
            let before = self.0.take();
            // A thread that is ending has no slot left to put back into.
            let _ = GIVEN_BACK.try_with(|slot| slot.set(before));
        }
    }
    let before = GIVEN_BACK.try_with(|slot| slot.replace(Some(Box::new(probe)))).ok().flatten();
    let _reset = Reset(before);
    run()
}

/// Calls the probe of a test in this thread ([`when_room_given_back`]), if one is set: taken out while it runs, so a room it gives back itself does not call it again.
fn room_given_back() {
    let _ = GIVEN_BACK.try_with(|slot| {
        if let Some(mut probe) = slot.take() {
            probe();
            // Put back unless the probe set another meanwhile.
            if let Some(other) = slot.replace(Some(probe)) {
                slot.set(Some(other));
            }
        }
    });
}

/// The room a read that must not wait is given beside a read that holds the budget ([`reserve_read_brief`]): what the reader keeps back from its pool for a list that grows
/// ([`diacraft_vsdx::cost::GROWTH_BYTES`], 64 MiB) and 128 MiB for the file, the package and the model.
pub const SLICE_BYTES: u64 = diacraft_vsdx::cost::GROWTH_BYTES + (128 << 20);

/// A total of held bytes: the process has one ([`PROCESS`]), and a test makes its own so that what it counts is its own (`Budget::private`, or a `static` of the unit tests below).
#[derive(Debug)]
struct Ledger {
    /// Every byte that is held: what the holders of drawings and stencils hold, and what the reads that are running have reserved.
    total: AtomicU64,
    /// The part of `total` that the reads that are running have reserved, the slice of a read that does not wait included.
    reserved: AtomicU64,
    /// The part of `reserved` that is a slice ([`SLICE_BYTES`]): room beside the budget, which no read waits for.
    slice: AtomicU64,
    /// How many readers are waiting for the room a read that is running holds.
    waiting: AtomicU64,
    /// What a waiting reader sleeps on, and what a reservation that is given back wakes ([`Ledger::reserve`]).
    gate: Mutex<()>,
    freed: Condvar,
}

/// Changes `counter` by `change`, with a compare-and-swap loop: the other threads of the process add and take at the same time.
fn update(counter: &AtomicU64, change: impl Fn(u64) -> u64) {
    let mut seen = counter.load(Ordering::Acquire);
    while let Err(now) = counter.compare_exchange_weak(seen, change(seen), Ordering::AcqRel, Ordering::Acquire) {
        seen = now;
    }
}

/// What a hold is in the ledger besides the total.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The memory a drawing, a stencil or a caller's model holds.
    Held,
    /// The memory a read that is running has reserved for itself.
    Reserved,
    /// The room a read that does not wait was given beside the budget.
    Slice,
}

/// What a reservation took.
struct Taken {
    /// What the process held and had reserved when it was looked at, before this: the figure a refusal is beside.
    beside: u64,
    /// The part of that which reads that held the budget had reserved.
    reads: u64,
    /// What was taken.
    bytes: u64,
    kind: Kind,
}

impl Ledger {
    const fn new() -> Ledger {
        Ledger {
            total: AtomicU64::new(0),
            reserved: AtomicU64::new(0),
            slice: AtomicU64::new(0),
            waiting: AtomicU64::new(0),
            gate: Mutex::new(()),
            freed: Condvar::new(),
        }
    }

    fn total(&self) -> u64 {
        self.total.load(Ordering::Acquire)
    }

    fn reserved(&self) -> u64 {
        self.reserved.load(Ordering::Acquire)
    }

    fn waiting(&self) -> u64 {
        self.waiting.load(Ordering::Acquire)
    }

    /// What the holders of drawings, stencils and models hold: the total less what the reads that are running have reserved.
    fn held(&self) -> u64 {
        self.total().saturating_sub(self.reserved())
    }

    /// What the reads that are running hold **of the budget**: what is reserved, less the slices (which are beside it).
    fn holding(&self) -> u64 {
        self.reserved().saturating_sub(self.slice.load(Ordering::Acquire))
    }

    /// The gate, locked. **Every change of the reserved part is made under it, with the total's**, so that a reader that looks at the two under it sees them as one moment: a total
    /// that has the room of a read that is running and a reserved part that has not yet is not seen, and a reader is not told that no read is running when one is. (Nothing that runs with the
    /// gate held can panic, and a gate that was poisoned all the same still guards the same figures.)
    fn locked(&self) -> MutexGuard<'_, ()> {
        self.gate.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds `n` to the total for a hold of a drawing, a stencil or a model, and never wraps.
    fn add(&self, n: u64) {
        if n > 0 {
            update(&self.total, |total| total.saturating_add(n));
        }
    }

    /// Takes `n` from the total (and from the reserved part, for a reservation), and never goes under nothing. A reservation of the budget that is given back wakes the readers that wait for it.
    fn take(&self, kind: Kind, n: u64) {
        if n == 0 {
            return;
        }
        match kind {
            Kind::Held => update(&self.total, |total| total.saturating_sub(n)),
            Kind::Reserved | Kind::Slice => {
                {
                    let _gate = self.locked();
                    update(&self.total, |total| total.saturating_sub(n));
                    update(&self.reserved, |reserved| reserved.saturating_sub(n));
                    if kind == Kind::Slice {
                        update(&self.slice, |slice| slice.saturating_sub(n));
                    }
                }
                if kind == Kind::Reserved {
                    self.freed.notify_all();
                }
                room_given_back();
            }
        }
    }

    /// Takes all that is left of `budget` for a read, **in one step**: what was held (the figure the reservation is beside), what the reads that held the budget had reserved, and what is taken.
    /// What is held when this is asked and what is taken are one figure, so that two threads never take the same room. The gate is held (the guard is the proof): the drawings' holds change the
    /// total without it, and the compare-and-swap is what is exact against them.
    fn take_the_rest(&self, _gate: &MutexGuard<'_, ()>, budget: u64) -> Taken {
        let reads = self.holding();
        let mut seen = self.total.load(Ordering::Acquire);
        loop {
            let left = budget.saturating_sub(seen);
            match self.total.compare_exchange_weak(seen, seen.saturating_add(left), Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => {
                    update(&self.reserved, |reserved| reserved.saturating_add(left));
                    return Taken { beside: seen, reads, bytes: left, kind: Kind::Reserved };
                }
                Err(now) => seen = now,
            }
        }
    }

    /// Takes a slice of `slice` bytes beside the budget, if no slice is out: the gate is held.
    fn take_a_slice(&self, _gate: &MutexGuard<'_, ()>, slice: u64) -> Option<Taken> {
        if slice == 0 || self.slice.load(Ordering::Acquire) > 0 {
            return None;
        }
        let reads = self.holding();
        let beside = self.total();
        update(&self.total, |total| total.saturating_add(slice));
        update(&self.reserved, |reserved| reserved.saturating_add(slice));
        update(&self.slice, |out| out.saturating_add(slice));
        Some(Taken { beside, reads, bytes: slice, kind: Kind::Slice })
    }

    /// Reserves the room for a read of a file out of `budget`.
    ///
    /// **A read that finds the budget held by a read that is running waits for it, up to `wait`**: the read that ends gives its reservation back and wakes the readers that wait, and the
    /// first to look takes all that is left. **While a read holds the budget it takes no part of what is free** (a drawing that is closed gives some back, and a reader that took it would be
    /// refused for want of room that is not the room it was to have). Room that drawings and stencils hold is not waited for (nothing a read does gives it back). When the wait is over, or
    /// was none, it takes what there is, which may be nothing: **and a read that is given a `slice` and finds the budget held takes the slice instead, when what is free is less**.
    /// The room and the reads that hold it are looked at under the gate, and the sleep gives the gate up in the same step, so that a read that ends is never missed.
    fn reserve(&self, budget: u64, wait: Duration, slice: u64) -> Taken {
        // A wait too long to add to the clock is no wait.
        let deadline = Instant::now().checked_add(wait);
        let mut gate = self.locked();
        let mut counted = false;
        while self.holding() > 0 {
            let Some(remaining) = deadline.and_then(|d| d.checked_duration_since(Instant::now())).filter(|d| !d.is_zero()) else { break };
            if !counted {
                self.waiting.fetch_add(1, Ordering::AcqRel);
                counted = true;
            }
            // Woken, spuriously or at the end of the wait, the room is looked at again at the top.
            gate = match self.freed.wait_timeout(gate, remaining.min(POLL)) {
                Ok((gate, _)) => gate,
                Err(poisoned) => poisoned.into_inner().0,
            };
        }
        let held_by_reads = self.holding() > 0;
        let free = budget.saturating_sub(self.total());
        let taken = match self.take_a_slice(&gate, if held_by_reads && free < slice { slice } else { 0 }) {
            Some(taken) => taken,
            None => self.take_the_rest(&gate, budget),
        };
        drop(gate);
        if counted {
            self.waiting.fetch_sub(1, Ordering::AcqRel);
        }
        taken
    }
}

/// What every [`Hold`] of the process holds, summed.
static PROCESS: Ledger = Ledger::new();

/// The ledger a [`Hold`], a [`Reservation`] or a [`Budget`] is on: the process's, which lives for the whole run, or a private one that its holders share.
#[derive(Clone, Debug)]
enum Handle {
    /// The process's ledger, or a `static` ledger of a unit test.
    Static(&'static Ledger),
    /// A ledger of its own (`Budget::private`), kept alive by every hold, reservation and session that is on it. Only a test makes one.
    #[cfg_attr(not(any(test, feature = "test-support")), allow(dead_code))]
    Shared(Arc<Ledger>),
}

impl Deref for Handle {
    type Target = Ledger;

    fn deref(&self) -> &Ledger {
        match self {
            Handle::Static(ledger) => ledger,
            Handle::Shared(ledger) => ledger,
        }
    }
}

impl From<&'static Ledger> for Handle {
    fn from(ledger: &'static Ledger) -> Handle {
        Handle::Static(ledger)
    }
}

/// **A memory budget: the total of what is held that a read must leave room for, and the reads that are running** (see the [module](self)). The process has one, [`Budget::process`],
/// that every session of the program is on; a test that shares its process with others makes a budget of its own (`Budget::private`) so that what it holds, and the reads it runs, are
/// its own. The handle is cheap to clone, and a clone is the same budget.
#[derive(Clone, Debug)]
pub struct Budget(Handle);

impl Budget {
    /// The budget of the process: the one the running program has, and the default of every session ([`crate::Session::new`]).
    #[must_use]
    pub fn process() -> Budget {
        Budget(Handle::Static(&PROCESS))
    }

    /// A budget of its own, with nothing held: what its holders hold, and the reads they run, are not counted in the process's, and the process's are not counted in it. Test support
    /// (the `test-support` feature): the running program has one budget, the process's.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn private() -> Budget {
        Budget(Handle::Shared(Arc::new(Ledger::new())))
    }

    /// Whether this is the budget of the process.
    #[must_use]
    pub fn is_process(&self) -> bool {
        matches!(&self.0, Handle::Static(ledger) if std::ptr::eq(*ledger, &PROCESS))
    }

    /// Whether `other` is this very budget (a clone of it).
    #[must_use]
    pub fn is_same(&self, other: &Budget) -> bool {
        match (&self.0, &other.0) {
            (Handle::Static(a), Handle::Static(b)) => std::ptr::eq(*a, *b),
            (Handle::Shared(a), Handle::Shared(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }

    /// The bytes held on this budget that a read leaves room for: every [`Hold`] on it that is alive, summed. **The reservations of the reads that are running are not in it**
    /// ([`Budget::reserved`]); see [`held`].
    #[must_use]
    pub fn held(&self) -> u64 {
        self.0.held()
    }

    /// How many reads are waiting for the room a read that is running holds ([`Budget::reserve_read_waiting`]).
    #[must_use]
    pub fn waiting_reads(&self) -> u64 {
        self.0.waiting()
    }

    /// What the reads that are running on this budget have reserved ([`Budget::reserve_read`]); see [`reserved`].
    #[must_use]
    pub fn reserved(&self) -> u64 {
        self.0.reserved()
    }

    /// The limits of a read made now on this budget; see [`read_limits`].
    #[must_use]
    pub fn read_limits(&self) -> diacraft_vsdx::Limits {
        limits_beside(self.0.total())
    }

    /// A hold of `bytes` on this budget: its total is `bytes` more until the hold is dropped.
    #[must_use]
    pub fn hold(&self, bytes: u64) -> Hold {
        Hold::on(self.0.clone(), bytes)
    }

    /// [`reserve_read`] on this budget: all that is left of it, without waiting.
    #[must_use]
    pub fn reserve_read(&self) -> Reservation {
        Reservation::waiting(self.0.clone(), diacraft_vsdx::MAX_MEMORY, Duration::ZERO)
    }

    /// [`reserve_read_waiting`] on this budget.
    #[must_use]
    pub fn reserve_read_waiting(&self, wait: Duration) -> Reservation {
        Reservation::waiting(self.0.clone(), diacraft_vsdx::MAX_MEMORY, wait)
    }

    /// [`reserve_read_brief`] on this budget.
    #[must_use]
    pub fn reserve_read_brief(&self) -> Reservation {
        Reservation::brief(self.0.clone(), diacraft_vsdx::MAX_MEMORY)
    }

    /// Makes this budget the **current** one of this thread until the guard is dropped (the one before it comes back then): the free functions of this module, [`Hold::new`] included,
    /// are on the current budget. A session enters its own while a command runs ([`crate::Session::budget`]).
    #[must_use = "the budget is current only while the guard lives"]
    pub fn enter(&self) -> Entered {
        let before = CURRENT.try_with(|current| current.replace(Some(self.clone()))).ok().flatten();
        Entered { before, thread: PhantomData }
    }
}

thread_local! {
    /// The budget the free functions of this module are on in this thread, while one is entered ([`Budget::enter`]); the process's when none is.
    static CURRENT: RefCell<Option<Budget>> = const { RefCell::new(None) };
}

/// Keeps a [`Budget`] current in this thread ([`Budget::enter`]), and puts the one that was current back when it is dropped. It stays in the thread that made it.
#[derive(Debug)]
pub struct Entered {
    before: Option<Budget>,
    /// Not `Send`: the current budget is the thread's.
    thread: PhantomData<*const ()>,
}

impl Drop for Entered {
    fn drop(&mut self) {
        let before = self.before.take();
        // A thread that is ending has no slot left to put back into.
        let _ = CURRENT.try_with(|current| current.replace(before));
    }
}

/// The budget the free functions of this module are on: the one entered in this thread ([`Budget::enter`]), else the process's.
#[must_use]
pub fn current() -> Budget {
    CURRENT.try_with(|current| current.borrow().clone()).ok().flatten().unwrap_or_else(Budget::process)
}

/// The bytes the current budget ([`current`]: the process's unless a session's command is running on another) holds that a read leaves room for: every [`Hold`] of a drawing, a stencil or a model
/// that is alive, summed. **The reservations of the reads that are running are not in it** ([`reserved`]): what a session's edit may leave of its model is the room the rest of the process
/// leaves it, and a read that is running holds all that is left of the budget, so that counting it there would take from an edit all its room, and an edit made while a cancelled Open still
/// parses would let go of every undo step it kept.
#[must_use]
pub fn held() -> u64 {
    current().held()
}

/// How many reads are waiting for the room a read that is running holds ([`reserve_read_waiting`]).
#[must_use]
pub fn waiting_reads() -> u64 {
    current().waiting_reads()
}

/// What the reads that are running have reserved ([`reserve_read`]) and the holds of drawings and stencils do not include: nothing when no file is being read. A read is given the budget less
/// [`held`] **and** this.
#[must_use]
pub fn reserved() -> u64 {
    current().reserved()
}

/// The limits of a read made now: the reader's own, with the memory it may use [`diacraft_vsdx::MAX_MEMORY`] less what the process holds and what the reads that are running have reserved.
/// **A read made with these holds nothing while it runs**, so another read that is running at the same moment is given the same room: a read takes a [`reserve_read`] and is given its
/// [`Reservation::limits`].
#[must_use]
pub fn read_limits() -> diacraft_vsdx::Limits {
    current().read_limits()
}

/// The limits of a read made beside `held` bytes: the reader's own, with `max_memory` what is left of the budget (nothing, when `held` is all of it or more).
#[must_use]
pub fn limits_beside(held: u64) -> diacraft_vsdx::Limits {
    let defaults = diacraft_vsdx::Limits::default();
    diacraft_vsdx::Limits { max_memory: defaults.max_memory.saturating_sub(held), ..defaults }
}

/// Bytes held for a read to leave room for, for as long as the `Hold` lives. See the [module](self).
///
/// **One hold changes by one thread at a time** ([`Hold::set`]): its figure and the total move together. (A hold that was changed from two threads took its new figure and then moved the total by
/// the difference, and a thread that took before the other had added was cut at nothing: what the other added was left in the total for good.)
#[derive(Debug)]
pub struct Hold {
    ledger: Handle,
    kind: Kind,
    /// What this hold has put in the ledger; the lock is held while the ledger is changed by the difference.
    bytes: Mutex<u64>,
}

/// The figure of a hold, locked. Nothing that runs with the lock held can panic, and a lock that was poisoned all the same still holds the figure.
fn locked(bytes: &Mutex<u64>) -> MutexGuard<'_, u64> {
    bytes.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Hold {
    /// A hold of `bytes`: the total of the current budget ([`current`]: the process's, or that of the session whose command is running) is `bytes` more until it is dropped.
    #[must_use]
    pub fn new(bytes: u64) -> Hold {
        current().hold(bytes)
    }

    fn on(ledger: impl Into<Handle>, bytes: u64) -> Hold {
        let ledger = ledger.into();
        ledger.add(bytes);
        Hold { ledger, kind: Kind::Held, bytes: Mutex::new(bytes) }
    }

    /// What this hold holds.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        *locked(&self.bytes)
    }

    /// Makes this hold `bytes`: the total of the budget it is on moves by the difference.
    pub fn set(&self, bytes: u64) {
        let mut own = locked(&self.bytes);
        let before = std::mem::replace(&mut *own, bytes);
        if bytes >= before {
            self.ledger.add(bytes - before);
        } else {
            self.ledger.take(self.kind, before - bytes);
        }
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        let own = match self.bytes.get_mut() {
            Ok(bytes) => std::mem::take(bytes),
            Err(poisoned) => std::mem::take(poisoned.into_inner()),
        };
        self.ledger.take(self.kind, own);
    }
}

/// What a read that is running has reserved of the budget: all that was left of it when the read began, held until the reservation is dropped. See the [module](self).
#[derive(Debug)]
pub struct Reservation {
    hold: Hold,
    /// What the process held and had reserved when the reservation was made (the reservations of other reads included), before this one.
    beside: u64,
    /// The part of that which reads that were running had reserved.
    beside_reads: u64,
}

/// Reserves what is left of the budget for a read that is about to parse a file ([`Reservation`]), **without waiting**. Nothing is left when the process holds the budget or more, or when
/// another read has reserved it: the reservation is then of nothing, and the reader refuses the file in words.
#[must_use]
pub fn reserve_read() -> Reservation {
    current().reserve_read()
}

/// [`reserve_read`] that **waits up to `wait` for a read that is running to end** when it holds the room: the read that is made after it (the window's next Open after a Cancel, while the
/// cancelled thread still parses) is then read against what the first leaves, as the real holds say, and is refused in words if the two do not fit together. It takes no part of what is free
/// while a read holds the budget.
#[must_use]
pub fn reserve_read_waiting(wait: Duration) -> Reservation {
    current().reserve_read_waiting(wait)
}

/// [`reserve_read`] for a read that **must not wait** (a stencil, read on the window's own thread): where a read holds the budget and less than a slice is free, it is given a slice
/// ([`SLICE_BYTES`]) beside the budget, one at a time, so that it is read beside the read that runs when it is small, as it was before reads held the budget.
#[must_use]
pub fn reserve_read_brief() -> Reservation {
    current().reserve_read_brief()
}

impl Reservation {
    fn taken(ledger: Handle, taken: Taken) -> Reservation {
        Reservation { hold: Hold { ledger, kind: taken.kind, bytes: Mutex::new(taken.bytes) }, beside: taken.beside, beside_reads: taken.reads }
    }

    /// A reservation that does not wait, on a ledger of a test's own.
    #[cfg(test)]
    fn on(ledger: impl Into<Handle>, budget: u64) -> Reservation {
        Reservation::waiting(ledger, budget, Duration::ZERO)
    }

    fn waiting(ledger: impl Into<Handle>, budget: u64, wait: Duration) -> Reservation {
        let ledger = ledger.into();
        let taken = ledger.reserve(budget, wait, 0);
        Reservation::taken(ledger, taken)
    }

    fn brief(ledger: impl Into<Handle>, budget: u64) -> Reservation {
        let ledger = ledger.into();
        let taken = ledger.reserve(budget, Duration::ZERO, SLICE_BYTES);
        Reservation::taken(ledger, taken)
    }

    /// What was reserved: the memory the read may use, the file it holds included.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        self.hold.bytes()
    }

    /// What the process held, beside this reservation, when it was made.
    #[must_use]
    pub fn beside(&self) -> u64 {
        self.beside
    }

    /// The part of [`Reservation::beside`] that reads which were running had reserved: a refusal says that a file is being read, and to wait for it.
    #[must_use]
    pub fn beside_reads(&self) -> u64 {
        self.beside_reads
    }

    /// The limits of the read: the reader's own, with the memory it may use what was reserved.
    #[must_use]
    pub fn limits(&self) -> diacraft_vsdx::Limits {
        diacraft_vsdx::Limits { max_memory: self.bytes(), ..diacraft_vsdx::Limits::default() }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    // Each test counts on a ledger of its own: the process's is shared with every other test of the binary, which holds and releases at the same time.

    #[test]
    fn a_hold_adds_its_bytes_and_gives_them_back_when_it_is_dropped() {
        static LEDGER: Ledger = Ledger::new();
        assert_eq!(LEDGER.total(), 0);
        let one = Hold::on(&LEDGER, 1_000);
        let two = Hold::on(&LEDGER, 250);
        assert_eq!((one.bytes(), two.bytes(), LEDGER.total()), (1_000, 250, 1_250));
        drop(one);
        assert_eq!(LEDGER.total(), 250);
        drop(two);
        assert_eq!(LEDGER.total(), 0);
        // A hold of nothing is nothing.
        drop(Hold::on(&LEDGER, 0));
        assert_eq!(LEDGER.total(), 0);
    }

    #[test]
    fn set_moves_the_total_by_the_difference_up_and_down_and_a_drop_gives_back_the_last_figure() {
        static LEDGER: Ledger = Ledger::new();
        let other = Hold::on(&LEDGER, 100);
        let hold = Hold::on(&LEDGER, 5_000);
        hold.set(8_000);
        assert_eq!((hold.bytes(), LEDGER.total()), (8_000, 8_100));
        hold.set(2_000);
        assert_eq!((hold.bytes(), LEDGER.total()), (2_000, 2_100));
        hold.set(2_000);
        assert_eq!(LEDGER.total(), 2_100, "the same figure changes nothing");
        hold.set(0);
        assert_eq!(LEDGER.total(), 100);
        hold.set(7);
        drop(hold);
        assert_eq!(LEDGER.total(), 100, "a drop gives back the last figure");
        drop(other);
        assert_eq!(LEDGER.total(), 0);
    }

    #[test]
    fn a_hold_in_a_thread_that_panics_is_given_back() {
        static LEDGER: Ledger = Ledger::new();
        let outcome = std::thread::spawn(|| {
            let _hold = Hold::on(&LEDGER, 4_321);
            assert_eq!(LEDGER.total(), 4_321);
            panic!("a thread that ends in a panic while it holds");
        })
        .join();
        assert!(outcome.is_err(), "the thread panicked");
        assert_eq!(LEDGER.total(), 0, "the unwind dropped the hold");
    }

    #[test]
    fn holds_made_and_dropped_in_many_threads_leave_nothing() {
        static LEDGER: Ledger = Ledger::new();
        let threads: Vec<_> = (1..=8u64)
            .map(|n| {
                std::thread::spawn(move || {
                    for k in 0..2_000u64 {
                        let hold = Hold::on(&LEDGER, n);
                        hold.set(n + k % 7);
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        assert_eq!(LEDGER.total(), 0);
    }

    #[test]
    fn one_hold_set_from_two_threads_at_once_leaves_the_total_at_its_own_figure() {
        // Two threads change one hold (a figure that goes up and down with nothing else held): the total must be the hold's own figure when they are done. The hold took its new figure
        // and then moved the total, so a thread that took before the other had added was cut at nothing, and the total was left with what the other added for good.
        static LEDGER: Ledger = Ledger::new();
        let hold = Hold::on(&LEDGER, 0);
        std::thread::scope(|scope| {
            scope.spawn(|| (0..1_500_000u64).for_each(|k| hold.set(1_000_000 + k % 3)));
            scope.spawn(|| (0..1_500_000u64).for_each(|_| hold.set(0)));
        });
        assert_eq!(LEDGER.total(), hold.bytes(), "the total is the figure of the one hold that is in it");
        drop(hold);
        assert_eq!(LEDGER.total(), 0, "and a drop gives back all of it");
    }

    #[test]
    fn the_total_neither_wraps_nor_goes_under_nothing() {
        static LEDGER: Ledger = Ledger::new();
        let a = Hold::on(&LEDGER, u64::MAX - 5);
        let b = Hold::on(&LEDGER, 100);
        assert_eq!(LEDGER.total(), u64::MAX, "it stops at the most");
        drop(b);
        drop(a);
        assert_eq!(LEDGER.total(), 0, "and a total that was cut at the most is never given back more than it has");
    }

    #[test]
    fn limits_beside_what_is_held_are_the_budget_less_it_and_never_under_nothing() {
        let budget = diacraft_vsdx::MAX_MEMORY;
        assert_eq!(limits_beside(0).max_memory, budget);
        assert_eq!(limits_beside(1_234).max_memory, budget - 1_234);
        assert_eq!(limits_beside(budget).max_memory, 0);
        assert_eq!(limits_beside(u64::MAX).max_memory, 0);
        // Every other limit is the reader's own.
        assert_eq!(limits_beside(1_000).max_items, diacraft_vsdx::Limits::default().max_items);
    }

    // ---------------------------------------------------------------------------------------------------------------------------------- the reservation of a read in flight

    /// The probe of a test ([`when_room_given_back`]) is called in its own thread each time a read's room is given back, after the ledger has it back, and for nothing else: not for a hold of a
    /// drawing, not for a reservation of nothing, not in another thread, and not once `run` is over.
    #[test]
    fn the_probe_of_a_test_is_called_when_a_read_gives_its_room_back_and_for_nothing_else() {
        use std::rc::Rc;
        static LEDGER: Ledger = Ledger::new();
        let calls = Rc::new(std::cell::Cell::new(Vec::new()));
        let probe = {
            let calls = Rc::clone(&calls);
            move || {
                let mut seen = calls.take();
                seen.push((LEDGER.total(), LEDGER.reserved()));
                calls.set(seen);
            }
        };
        when_room_given_back(probe, || {
            let drawing = Hold::on(&LEDGER, 1_000);
            let first = Reservation::on(&LEDGER, 10_000);
            let nothing = Reservation::on(&LEDGER, 10_000);
            drop(nothing);
            drop(drawing);
            std::thread::spawn(|| drop(Reservation::on(&LEDGER, 10_000))).join().unwrap();
            assert!(calls.take().is_empty(), "a hold, a reservation of nothing and another thread's reservation call nothing");
            drop(first);
            assert_eq!(calls.take(), [(0, 0)], "called once, with the room back in the ledger");
            let slice = Reservation::brief(&LEDGER, 10_000);
            drop(slice);
            assert_eq!(calls.take(), [(0, 0)], "a slice, or the rest that a read that must not wait takes, is a room too");
        });
        drop(Reservation::on(&LEDGER, 10_000));
        assert!(calls.take().is_empty(), "nothing once run is over");
    }

    #[test]
    fn a_reservation_takes_what_is_left_of_the_budget_and_a_second_finds_nothing_until_the_first_is_dropped() {
        static LEDGER: Ledger = Ledger::new();
        let drawing = Hold::on(&LEDGER, 1_000);
        let first = Reservation::on(&LEDGER, 10_000);
        assert_eq!((first.bytes(), first.beside(), first.beside_reads()), (9_000, 1_000, 0));
        assert_eq!(LEDGER.held(), 1_000, "what is held is what the drawings hold, and the reservation is not in it");
        assert_eq!(
            (LEDGER.total(), LEDGER.reserved()),
            (10_000, 9_000),
            "the reservation is in the total, and is told apart from what a drawing holds"
        );
        // A read that is running at the same moment is given nothing, and says that a read is running.
        let second = Reservation::on(&LEDGER, 10_000);
        assert_eq!((second.bytes(), second.beside(), second.beside_reads()), (0, 10_000, 9_000));
        assert_eq!((LEDGER.total(), LEDGER.reserved()), (10_000, 9_000), "a reservation of nothing changes nothing");
        drop(second);
        assert_eq!((LEDGER.total(), LEDGER.reserved()), (10_000, 9_000), "and gives back nothing");
        drop(first);
        assert_eq!((LEDGER.total(), LEDGER.reserved()), (1_000, 0), "the first gives back all it took, and the drawing is still held");
        let third = Reservation::on(&LEDGER, 10_000);
        assert_eq!(third.bytes(), 9_000, "what was given back can be taken again");
        drop(third);
        drop(drawing);
        assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0));
    }

    #[test]
    fn a_reservation_beside_the_whole_budget_or_more_is_of_nothing_and_nothing_wraps() {
        static LEDGER: Ledger = Ledger::new();
        let drawing = Hold::on(&LEDGER, 20_000);
        let none = Reservation::on(&LEDGER, 10_000);
        assert_eq!((none.bytes(), none.beside()), (0, 20_000));
        assert_eq!(LEDGER.total(), 20_000, "nothing was taken from a total that is over the budget");
        assert_eq!(none.limits().max_memory, 0);
        drop((none, drawing));
        assert_eq!(LEDGER.total(), 0);
    }

    #[test]
    fn the_limits_of_a_reservation_are_the_readers_own_with_the_memory_it_took() {
        static LEDGER: Ledger = Ledger::new();
        let _drawing = Hold::on(&LEDGER, 1_234_567);
        let reservation = Reservation::on(&LEDGER, diacraft_vsdx::MAX_MEMORY);
        let limits = reservation.limits();
        assert_eq!(limits.max_memory, diacraft_vsdx::MAX_MEMORY - 1_234_567);
        assert_eq!(limits.max_memory, reservation.bytes());
        let own = diacraft_vsdx::Limits::default();
        assert_eq!((limits.max_items, limits.max_xml_bytes), (own.max_items, own.max_xml_bytes), "every other limit is the reader's own");
    }

    #[test]
    fn a_reservation_in_a_thread_that_panics_or_that_is_cancelled_is_given_back() {
        static LEDGER: Ledger = Ledger::new();
        let outcome = std::thread::spawn(|| {
            let reservation = Reservation::on(&LEDGER, 7_000);
            assert_eq!((reservation.bytes(), LEDGER.reserved()), (7_000, 7_000));
            panic!("a read that ends in a panic while it holds its reservation");
        })
        .join();
        assert!(outcome.is_err(), "the thread panicked");
        assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0), "the unwind dropped the reservation");
        // A read that is cancelled still runs to its end (a thread cannot be stopped); the reservation goes with it, whether or not anyone waits for the answer.
        let (done, wait) = std::sync::mpsc::channel::<()>();
        let reader = std::thread::spawn(move || {
            let _reservation = Reservation::on(&LEDGER, 7_000);
            let _ = wait.recv();
        });
        while LEDGER.reserved() == 0 {
            std::thread::yield_now();
        }
        assert_eq!(LEDGER.total(), 7_000, "while it runs it holds");
        drop(done);
        reader.join().unwrap();
        assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0), "and when it ends it gives it back");
    }

    #[test]
    fn a_reservation_that_waits_is_given_the_room_when_the_read_that_holds_it_ends() {
        static LEDGER: Ledger = Ledger::new();
        let running = Reservation::on(&LEDGER, 10_000);
        assert_eq!(running.bytes(), 10_000);
        let waiter = std::thread::spawn(|| Reservation::waiting(&LEDGER, 10_000, std::time::Duration::from_secs(600)));
        // The reader is in the wait before the read that holds the room ends (the waiter is counted from the moment it waits).
        while LEDGER.waiting() == 0 {
            std::thread::yield_now();
        }
        assert_eq!(LEDGER.reserved(), 10_000, "the read that runs still holds, and the waiter has taken nothing");
        drop(running);
        let got = waiter.join().unwrap();
        assert_eq!(got.bytes(), 10_000, "the room the read held is the waiter's when it ends");
        assert_eq!(LEDGER.waiting(), 0, "and nobody waits");
        drop(got);
        assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0));
    }

    #[test]
    fn a_reservation_that_waits_gives_up_when_the_wait_ends_and_the_room_is_still_held() {
        static LEDGER: Ledger = Ledger::new();
        let running = Reservation::on(&LEDGER, 10_000);
        let none = Reservation::waiting(&LEDGER, 10_000, std::time::Duration::from_millis(30));
        assert_eq!((none.bytes(), none.beside(), none.beside_reads()), (0, 10_000, 10_000), "nothing was taken, and it says a read holds the room");
        assert_eq!(LEDGER.waiting(), 0);
        drop((none, running));
        assert_eq!(LEDGER.total(), 0);
    }

    #[test]
    fn a_reservation_does_not_wait_for_room_that_drawings_hold_and_no_read_gives_back() {
        static LEDGER: Ledger = Ledger::new();
        let drawing = Hold::on(&LEDGER, 20_000);
        // A wait of ten minutes that is not cut short would stay in this test until the runner ends it: no read holds, so there is nothing to wait for.
        let none = Reservation::waiting(&LEDGER, 10_000, std::time::Duration::from_secs(600));
        assert_eq!((none.bytes(), none.beside(), none.beside_reads()), (0, 20_000, 0));
        drop((none, drawing));
        assert_eq!(LEDGER.total(), 0);
    }

    #[test]
    fn readers_that_wait_for_each_other_never_share_the_room_and_every_one_is_given_it_in_turn() {
        static LEDGER: Ledger = Ledger::new();
        static LIVE: AtomicU64 = AtomicU64::new(0);
        const BUDGET: u64 = 1_000;
        let threads: Vec<_> = (0..8)
            .map(|_| {
                std::thread::spawn(|| {
                    let mut turns = 0u32;
                    for _ in 0..200 {
                        let reservation = Reservation::waiting(&LEDGER, BUDGET, std::time::Duration::from_secs(600));
                        let bytes = reservation.bytes();
                        assert_eq!(bytes, BUDGET, "with no drawing held, each is given all of it in its turn");
                        let live = LIVE.fetch_add(bytes, Ordering::SeqCst) + bytes;
                        assert!(live <= BUDGET, "the reservations that are alive together are {live} of a budget of {BUDGET}");
                        LIVE.fetch_sub(bytes, Ordering::SeqCst);
                        turns += 1;
                    }
                    turns
                })
            })
            .collect();
        let turns: u32 = threads.into_iter().map(|t| t.join().unwrap()).sum();
        assert_eq!(turns, 8 * 200);
        assert_eq!((LEDGER.total(), LEDGER.reserved(), LEDGER.waiting()), (0, 0, 0));
    }

    #[test]
    fn a_waiter_takes_no_part_of_the_room_a_drawing_gives_back_while_a_read_still_holds_the_budget() {
        // A drawing that is closed while a read waits gives part of the budget back, and the read that holds the rest has not ended. A waiter that took that part
        // was given too little, and was refused at once where main opens the file.
        static LEDGER: Ledger = Ledger::new();
        let drawing = Hold::on(&LEDGER, 4_000);
        let running = Reservation::on(&LEDGER, 10_000);
        assert_eq!(running.bytes(), 6_000);
        let waiter = std::thread::spawn(|| Reservation::waiting(&LEDGER, 10_000, std::time::Duration::from_secs(600)));
        while LEDGER.waiting() == 0 {
            std::thread::yield_now();
        }
        drop(drawing);
        // The waiter is given every chance to take what is free (it looks again every `POLL`, and one that took it would have stopped waiting).
        let at = Instant::now();
        while LEDGER.waiting() == 1 && at.elapsed() < Duration::from_millis(300) {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(LEDGER.waiting(), 1, "it is waiting still");
        assert_eq!((LEDGER.total(), LEDGER.reserved()), (6_000, 6_000), "and has taken nothing of the 4,000 that are free");
        drop(running);
        let got = waiter.join().unwrap();
        assert_eq!((got.bytes(), got.beside(), got.beside_reads()), (10_000, 0, 0), "it is given all of it when the read that held it has ended");
        assert_eq!(LEDGER.waiting(), 0);
    }

    #[test]
    fn a_waiter_whose_wait_is_over_takes_what_there_is_and_says_a_read_holds_the_rest() {
        static LEDGER: Ledger = Ledger::new();
        let drawing = Hold::on(&LEDGER, 4_000);
        let running = Reservation::on(&LEDGER, 10_000);
        drop(drawing);
        let got = Reservation::waiting(&LEDGER, 10_000, Duration::from_millis(30));
        assert_eq!((got.bytes(), got.beside(), got.beside_reads()), (4_000, 6_000, 6_000));
        drop((got, running));
        assert_eq!((LEDGER.total(), LEDGER.reserved(), LEDGER.waiting()), (0, 0, 0));
    }

    #[test]
    fn a_brief_reservation_is_given_a_slice_beside_a_read_that_holds_the_budget_one_at_a_time_and_no_read_waits_for_a_slice() {
        static LEDGER: Ledger = Ledger::new();
        // A budget of ten slices, and a drawing of one.
        const SLICE: u64 = SLICE_BYTES;
        let (budget, drawing) = (10 * SLICE, Hold::on(&LEDGER, SLICE));
        // Nothing holds the budget: a brief read is given what is left, as any read is, and no slice.
        let alone = Reservation::brief(&LEDGER, budget);
        assert_eq!((alone.bytes(), alone.beside_reads()), (9 * SLICE, 0));
        drop(alone);
        let running = Reservation::on(&LEDGER, budget);
        assert_eq!(running.bytes(), 9 * SLICE);
        // A read holds it all: a brief read is given a slice, beside the budget, and a second finds none while the first is out.
        let first = Reservation::brief(&LEDGER, budget);
        assert_eq!((first.bytes(), first.beside(), first.beside_reads()), (SLICE, budget, 9 * SLICE));
        assert_eq!(
            (LEDGER.held(), LEDGER.holding(), LEDGER.reserved()),
            (SLICE, 9 * SLICE, 10 * SLICE),
            "the slice is reserved, and is not held and is not of the budget"
        );
        let second = Reservation::brief(&LEDGER, budget);
        assert_eq!(second.bytes(), 0);
        assert_eq!(LEDGER.reserved(), 10 * SLICE, "a second slice is not taken");
        // A read that waits does not wait for a slice: with the read that held the budget gone, it is given all that is left at once (ten minutes would be a test that did not end).
        drop((second, running));
        let waiter = Reservation::waiting(&LEDGER, budget, Duration::from_secs(600));
        assert_eq!(waiter.bytes(), 8 * SLICE, "it did not wait for the slice that is out, and is given what is left beside it and the drawing");
        drop((waiter, first));
        assert_eq!(
            (LEDGER.total(), LEDGER.reserved(), LEDGER.holding()),
            (SLICE, 0, 0),
            "and the slice that is given back leaves the figures as they were"
        );
        // The slice is taken again once it has been given back.
        let running = Reservation::on(&LEDGER, budget);
        let again = Reservation::brief(&LEDGER, budget);
        assert_eq!(again.bytes(), SLICE);
        drop((again, running, drawing));
        assert_eq!((LEDGER.total(), LEDGER.reserved()), (0, 0));
    }

    #[test]
    fn a_brief_reservation_is_given_no_slice_when_drawings_hold_the_budget_and_no_read_runs() {
        // A slice is room beside a read that holds the budget. Drawings that hold the budget, and no read running, leave nothing for a read and no slice: the slice would be room beside
        // nothing, on top of a budget that is held (the review, W2).
        static LEDGER: Ledger = Ledger::new();
        const BUDGET: u64 = 10 * SLICE_BYTES;
        let drawings = Hold::on(&LEDGER, BUDGET);
        let brief = Reservation::brief(&LEDGER, BUDGET);
        assert_eq!((brief.bytes(), brief.beside(), brief.beside_reads()), (0, BUDGET, 0));
        assert_eq!(
            (LEDGER.total(), LEDGER.reserved(), LEDGER.slice.load(Ordering::Acquire)),
            (BUDGET, 0, 0),
            "nothing was taken, and no slice is out"
        );
        let past = Hold::on(&LEDGER, 3 * SLICE_BYTES);
        let brief_past = Reservation::brief(&LEDGER, BUDGET);
        assert_eq!(brief_past.bytes(), 0, "drawings past the budget leave nothing either");
        drop((brief, brief_past, past, drawings));
        assert_eq!(LEDGER.total(), 0);
    }

    #[test]
    fn a_brief_reservation_is_given_what_is_free_and_not_a_slice_when_that_is_a_slice_or_more() {
        static LEDGER: Ledger = Ledger::new();
        let drawing = Hold::on(&LEDGER, 5 * SLICE_BYTES);
        let running = Reservation::on(&LEDGER, 10 * SLICE_BYTES);
        assert_eq!(running.bytes(), 5 * SLICE_BYTES);
        drop(drawing);
        let brief = Reservation::brief(&LEDGER, 10 * SLICE_BYTES);
        assert_eq!((brief.bytes(), brief.beside_reads()), (5 * SLICE_BYTES, 5 * SLICE_BYTES), "what is free, which is more than a slice");
        assert_eq!(LEDGER.slice.load(Ordering::Acquire), 0, "and no slice is out");
        drop((brief, running));
        assert_eq!(LEDGER.total(), 0);
    }

    #[test]
    fn the_wait_a_read_is_given_is_the_one_that_was_set_and_is_thirty_seconds_until_then() {
        assert_eq!(read_wait(), READ_WAIT);
        assert_eq!(READ_WAIT, Duration::from_secs(30));
        set_read_wait(Duration::from_millis(1_234));
        assert_eq!(read_wait(), Duration::from_millis(1_234));
        set_read_wait(Duration::ZERO);
        assert_eq!(read_wait(), Duration::ZERO);
        set_read_wait(READ_WAIT);
        assert_eq!(read_wait(), READ_WAIT);
    }

    #[test]
    fn the_figures_of_a_budget_follow_the_reads_that_run_the_reads_that_wait_and_the_holds() {
        // A budget of this test's own: the process's is shared with every other test of the binary when the tests run in one process.
        let budget = Budget::private();
        assert_eq!((budget.held(), budget.reserved(), budget.waiting_reads()), (0, 0, 0));
        let drawing = budget.hold(5_000);
        assert_eq!((budget.held(), budget.reserved()), (5_000, 0));
        assert_eq!(budget.read_limits().max_memory, diacraft_vsdx::MAX_MEMORY - 5_000, "a read made now is given the budget less what is held");
        let running = budget.reserve_read();
        assert_eq!(running.bytes(), diacraft_vsdx::MAX_MEMORY - 5_000);
        assert_eq!((budget.held(), budget.reserved()), (5_000, running.bytes()), "the reservation is not held, and is reserved");
        assert_eq!(budget.read_limits().max_memory, 0, "and a read made now is given nothing");
        let waiter = std::thread::spawn({
            let budget = budget.clone();
            move || budget.reserve_read_waiting(Duration::from_secs(600))
        });
        while budget.waiting_reads() == 0 {
            std::thread::yield_now();
        }
        assert_eq!(budget.waiting_reads(), 1);
        drop(running);
        let got = waiter.join().unwrap();
        assert_eq!((got.bytes(), budget.waiting_reads(), budget.reserved()), (diacraft_vsdx::MAX_MEMORY - 5_000, 0, got.bytes()));
        drop((got, drawing));
        assert_eq!((budget.held(), budget.reserved(), budget.waiting_reads()), (0, 0, 0));
    }

    #[test]
    fn a_private_budget_counts_nothing_of_another_and_is_given_back_from_any_thread() {
        // (The process's budget is shared with every other test of the binary, so what it holds cannot be asserted in a process that runs them together: two budgets of this test's own.)
        let (process, own, other) = (Budget::process(), Budget::private(), Budget::private());
        assert!(process.is_process() && !own.is_process());
        assert!(own.is_same(&own.clone()) && !own.is_same(&process) && !own.is_same(&other) && process.is_same(&Budget::process()));
        let held = own.hold(7_000);
        let reading = own.reserve_read();
        assert_eq!((own.held(), own.reserved(), reading.bytes()), (7_000, diacraft_vsdx::MAX_MEMORY - 7_000, diacraft_vsdx::MAX_MEMORY - 7_000));
        // What the one holds and reads is nothing of the other's: a read on the other budget is given all of it, as if nothing ran.
        assert_eq!((other.held(), other.reserved(), other.waiting_reads()), (0, 0, 0));
        let beside = other.reserve_read();
        assert_eq!((beside.bytes(), beside.beside(), beside.beside_reads()), (diacraft_vsdx::MAX_MEMORY, 0, 0));
        drop(beside);
        // A hold and a reservation made in one thread are given back from another.
        std::thread::spawn(move || drop((held, reading))).join().unwrap();
        assert_eq!((own.held(), own.reserved()), (0, 0));
    }

    #[test]
    fn the_free_functions_are_on_the_budget_that_is_entered_in_the_thread_and_on_the_process_where_none_is() {
        let (own, inner) = (Budget::private(), Budget::private());
        assert!(current().is_process(), "nothing entered: the process's");
        {
            let _entered = own.enter();
            assert!(current().is_same(&own));
            let hold = Hold::new(1_234);
            assert_eq!((held(), own.held()), (1_234, 1_234), "a hold is on the budget that is current");
            {
                let _nested = inner.enter();
                assert!(current().is_same(&inner), "the budget entered last is the current one");
                let nested = Hold::new(5);
                assert_eq!((inner.held(), own.held()), (5, 1_234));
                drop(nested);
            }
            assert!(current().is_same(&own), "and the one before it comes back when its guard is dropped");
            // Another thread has entered nothing: it is on the process's budget.
            std::thread::scope(|scope| {
                scope.spawn(|| assert!(current().is_process())).join().unwrap();
            });
            // A hold goes back to the budget it was made on, whichever is current when it is dropped.
            let elsewhere = inner.enter();
            drop(hold);
            assert_eq!(own.held(), 0);
            drop(elsewhere);
        }
        assert!(current().is_process(), "all guards dropped: the process's again");
        assert_eq!((own.held(), inner.held()), (0, 0));
    }

    #[test]
    fn reservations_made_in_many_threads_never_share_the_same_room() {
        static LEDGER: Ledger = Ledger::new();
        static LIVE: AtomicU64 = AtomicU64::new(0);
        const BUDGET: u64 = 1_000;
        let threads: Vec<_> = (0..8)
            .map(|_| {
                std::thread::spawn(|| {
                    let mut took = 0u64;
                    for _ in 0..20_000 {
                        let reservation = Reservation::on(&LEDGER, BUDGET);
                        let bytes = reservation.bytes();
                        took += bytes;
                        let live = LIVE.fetch_add(bytes, Ordering::SeqCst) + bytes;
                        assert!(live <= BUDGET, "the reservations that are alive together are {live} of a budget of {BUDGET}");
                        assert!(LEDGER.total() <= BUDGET, "the total is never past the budget when only reads hold");
                        LIVE.fetch_sub(bytes, Ordering::SeqCst);
                    }
                    took
                })
            })
            .collect();
        let took: u64 = threads.into_iter().map(|t| t.join().unwrap()).sum();
        assert!(took > 0, "some read was given room");
        assert_eq!((LEDGER.total(), LEDGER.reserved(), LIVE.load(Ordering::SeqCst)), (0, 0, 0));
    }
}
