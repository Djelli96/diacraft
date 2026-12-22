//! The interval one press of the Configure Refresh spinner gives (`stepped`), for every number the box may hold.
use super::*;

/// `stepped` for **every** `u32` and both directions: the interval stays from 1 to [`MOST_INTERVAL`] (1,440); up gives one more, or 1,440 at and past it; down gives one less, or 1
/// from 0 and 1, or 1,440 from past 1,441. Worked in `u64`, where nothing saturates.
#[kani::proof]
fn a_press_of_the_spinner_keeps_the_interval_from_a_minute_to_a_day() {
    let now: u32 = kani::any();
    let up: bool = kani::any();
    let got = stepped(now, up);
    assert!((1..=MOST_INTERVAL).contains(&got));
    let (now, most) = (u64::from(now), u64::from(MOST_INTERVAL));
    let want = if up {
        (now + 1).min(most)
    } else if now <= 1 {
        1
    } else {
        (now - 1).min(most)
    };
    assert!(u64::from(got) == want);
    kani::cover!(up & (now == most), "up from a day stays a day");
    kani::cover!(!up & (now == 0), "down from nothing gives a minute");
    kani::cover!(!up & (now == u64::from(u32::MAX)), "down from the largest number gives a day");
    kani::cover!(up & (now == 5), "up moves by a minute");
}
