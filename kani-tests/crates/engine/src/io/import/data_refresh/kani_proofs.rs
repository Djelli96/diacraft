//! Kani harness of when a data set is due for a refresh by the clock: [`is_due`], for every interval, last time and time now.
//!
//! **Not proved here** (out of Kani's reach, or holding by reading): [`match_rows`] through `by_place` and `by_key`, which keep their rows in a `HashSet` and a `HashMap`
//! of `VecDeque`s. By reading, a new row id comes from `checked_add` (refused, never wrapped), and the kept, added and removed counts add up because each new row is either
//! kept or added, once.

use super::is_due;

/// [`is_due`] for **every** interval, last time and time now: it never overflows or panics; 0 minutes is never due; a set never read is due at once; otherwise it is due
/// exactly when at least the interval has passed, the time passed taken as an exact number (so a clock set back is never due, and no difference is cut short); and a set
/// due at one time is due at every later time.
#[kani::proof]
fn a_set_is_due_exactly_when_its_minutes_have_passed_since_its_last_read() {
    let minutes: u32 = kani::any();
    let last: Option<i64> = kani::any();
    let now: i64 = kani::any();
    let due = is_due(minutes, last, now);
    // The interval in seconds, exactly: a u32 of minutes times 60 is below 2^38.
    let interval = i128::from(minutes) * 60;
    if minutes == 0 {
        assert!(!due);
    } else if let Some(at) = last {
        let passed = i128::from(now) - i128::from(at);
        assert_eq!(due, passed >= interval);
    } else {
        assert!(due);
    }
    let later: i64 = kani::any();
    kani::assume(later >= now);
    if due {
        assert!(is_due(minutes, last, later));
    }
    kani::cover!(due & last.is_some(), "due after its interval");
    kani::cover!(!due & (minutes > 0) & last.is_some(), "not due yet");
    kani::cover!(last.is_some_and(|at| now < at) & (minutes > 0), "a clock set back");
    kani::cover!(last.is_some_and(|at| now.checked_sub(at).is_none()) & due, "a difference past i64 that is due");
    kani::cover!((minutes == u32::MAX) & due & last.is_some(), "the longest interval, passed");
}
