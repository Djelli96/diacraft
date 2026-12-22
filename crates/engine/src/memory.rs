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
/// How long a read waits for the read that holds the budget: [`READ_WAIT`] unless it was set ([`set_read_wait`]).
/// What a test runs at the moment a read's room is given back ([`when_room_given_back`]).
type Probe = Box<dyn FnMut()>;
    static GIVEN_BACK: std::cell::Cell<Option<Probe>> = const { std::cell::Cell::new(None) };
}

/// Calls the probe of a test in this thread ([`when_room_given_back`]), if one is set: taken out while it runs, so a room it gives back itself does not call it again.
fn room_given_back() {
/// The room a read that must not wait is given beside a read that holds the budget ([`reserve_read_brief`]): what the reader keeps back from its pool for a list that grows
/// A total of held bytes: the process has one ([`PROCESS`]), and a test makes its own so that what it counts is its own (`Budget::private`, or a `static` of the unit tests below).
}

                room_given_back();
        let deadline = Instant::now().checked_add(wait);
            let Some(remaining) = deadline.and_then(|d| d.checked_duration_since(Instant::now())).filter(|d| !d.is_zero()) else { break };
/// The ledger a [`Hold`], a [`Reservation`] or a [`Budget`] is on: the process's, which lives for the whole run, or a private one that its holders share.
#[derive(Clone, Debug)]
enum Handle {
    #[cfg_attr(not(any(test, feature = "test-support")), allow(dead_code))]
/// **A memory budget: the total of what is held that a read must leave room for, and the reads that are running** (see the [module](self)). The process has one, [`Budget::process`],
pub struct Budget(Handle);
    #[cfg(any(test, feature = "test-support"))]


    /// The bytes held on this budget that a read leaves room for: every [`Hold`] on it that is alive, summed. **The reservations of the reads that are running are not in it**
    /// ([`Budget::reserved`]); see [`held`].
    /// What the reads that are running on this budget have reserved ([`Budget::reserve_read`]); see [`reserved`].
    before: Option<Budget>,
    /// Not `Send`: the current budget is the thread's.
    thread: PhantomData<*const ()>,
/// The budget the free functions of this module are on: the one entered in this thread ([`Budget::enter`]), else the process's.
/// What the reads that are running have reserved ([`reserve_read`]) and the holds of drawings and stencils do not include: nothing when no file is being read. A read is given the budget less
/// [`held`] **and** this.
#[must_use]
pub fn reserved() -> u64 {
    current().reserved()
}

pub fn limits_beside(held: u64) -> diacraft_vsdx::Limits {
/// Bytes held for a read to leave room for, for as long as the `Hold` lives. See the [module](self).
    ledger: Handle,
    kind: Kind,
    /// What this hold has put in the ledger; the lock is held while the ledger is changed by the difference.
    bytes: Mutex<u64>,
    fn on(ledger: impl Into<Handle>, bytes: u64) -> Hold {
/// What a read that is running has reserved of the budget: all that was left of it when the read began, held until the reservation is dropped. See the [module](self).
#[derive(Debug)]
pub struct Reservation {
    hold: Hold,
    /// What the process held and had reserved when the reservation was made (the reservations of other reads included), before this one.
    beside: u64,
    /// The part of that which reads that were running had reserved.
    beside_reads: u64,
}

/// ([`SLICE_BYTES`]) beside the budget, one at a time, so that it is read beside the read that runs when it is small, as it was before reads held the budget.
    /// A reservation that does not wait, on a ledger of a test's own.
    #[cfg(test)]
    fn on(ledger: impl Into<Handle>, budget: u64) -> Reservation {

    fn waiting(ledger: impl Into<Handle>, budget: u64, wait: Duration) -> Reservation {
    fn brief(ledger: impl Into<Handle>, budget: u64) -> Reservation {
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    // ---------------------------------------------------------------------------------------------------------------------------------- the reservation of a read in flight

    /// The probe of a test ([`when_room_given_back`]) is called in its own thread each time a read's room is given back, after the ledger has it back, and for nothing else: not for a hold of a
        assert_eq!(
            (LEDGER.total(), LEDGER.reserved()),
            (10_000, 9_000),
            "the reservation is in the total, and is told apart from what a drawing holds"
        );
        static LEDGER: Ledger = Ledger::new();
        let running = Reservation::on(&LEDGER, 10_000);
        let none = Reservation::waiting(&LEDGER, 10_000, std::time::Duration::from_millis(30));
        // A drawing that is closed while a read waits gives part of the budget back, and the read that holds the rest has not ended. A waiter that took that part
        // was given too little, and was refused at once where main opens the file.
        static LEDGER: Ledger = Ledger::new();
        while LEDGER.waiting() == 0 {
            std::thread::yield_now();
        }
        drop(drawing);
        // The waiter is given every chance to take what is free (it looks again every `POLL`, and one that took it would have stopped waiting).
        let at = Instant::now();
        while LEDGER.waiting() == 1 && at.elapsed() < Duration::from_millis(300) {
            std::thread::sleep(Duration::from_millis(2));
        static LEDGER: Ledger = Ledger::new();
        let got = Reservation::waiting(&LEDGER, 10_000, Duration::from_millis(30));
        // nothing, on top of a budget that is held (the review, W2).
        assert_eq!(
            (LEDGER.total(), LEDGER.reserved(), LEDGER.slice.load(Ordering::Acquire)),
            (BUDGET, 0, 0),
            "nothing was taken, and no slice is out"
        );
}
