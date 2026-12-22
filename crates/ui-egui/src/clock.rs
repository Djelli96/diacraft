//! The window's clock: **the one place the window's own logic reads the time**.
//!
//! The window decides some things by how long ago something happened: a view that has stood still for [`crate::canvas::picture::REST_AFTER`] is drawn again in
//! full, a drawing that failed is not asked for again for a second, the outline of a finished edit is kept for a second and a half while the picture
//! catches up, the progress card counts the seconds a file takes. If those read the machine's clock, **what a test sees depends on how fast the machine is**:
//! on a busy runner the time runs out in the middle of a test's frames and the window does work (and repaints) a quick machine never did, and the test
//! fails at random (GitHub run 42398195820: "Harness::run exceeded max_steps (4). It would have settled after 7 steps").
//!
//! So the window takes a [`Clock`]. The application's is the machine's ([`Clock::real`]). A test's is a [`Clock::manual`]: **it stands still until the test
//! advances it** (`Rest::advance` in the tests' support), so the window's timed work happens when the test says time has passed and at no other moment, and
//! never because the machine was slow. `tests/it/clock.rs` holds the window to it, and scans the sources so that nothing else reads the time.
//!
//! The control channel's quit delay (`app.quit`) and screenshot timeout are under the clock too: each is a reading of the window's clock plus the delay, so a
//! test lets the delay pass by advancing the clock (`Rest::advance`) and asserts the close, or the refusal, by that time and by frames, and never by the
//! machine's time (a test that measured the delay in real time from a moment after the window had started counting it failed on a busy machine).
//!
//! Not under the clock: what is about real time on purpose (the render worker's own limits on its thread, and the timed repaints that wake the window,
//! to look at the clock again or to poll a thread: the tests wait for those threads by what they hold, `Rest::rest`).

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use web_time::Instant;

/// A source of time: how long since it began. Cloned, it is the same clock.
#[derive(Clone, Debug)]
pub struct Clock(Kind);

#[derive(Clone, Debug)]
enum Kind {
    /// The machine's clock, from the moment the clock was made.
    Real(Instant),
    /// How long a test has let pass.
    Manual(Arc<Mutex<Duration>>),
    /// A clock that goes `step` further each time it is read: a test's way of making the machine look slow (frames that each take `step`, so that the
    /// window's timers run out in the middle of a test, whatever machine it runs on).
    Ticking(Arc<Mutex<Duration>>, Duration),
impl Clock {
    /// The machine's clock.
    pub fn real() -> Clock {
        Clock(Kind::Real(Instant::now()))
        Clock(Kind::Ticking(Arc::new(Mutex::new(Duration::ZERO)), step))
    }

        Clock(Kind::Manual(Arc::new(Mutex::new(Duration::ZERO))))
        match &self.0 {
            Kind::Real(began) => began.elapsed(),
            Kind::Ticking(passed, step) => {
                let mut passed = passed.lock().unwrap_or_else(PoisonError::into_inner);
                *passed = passed.saturating_add(*step);
                *passed
            }
            Kind::Manual(passed) => *passed.lock().unwrap_or_else(PoisonError::into_inner),
        }
        if let Kind::Manual(passed) = &self.0 {
        matches!(self.0, Kind::Manual(_))
    }
}

#[cfg(test)]
mod tests {
}
