use std::time::Duration;

use egui::Id;

use super::{Pointing, REST, Ready};

const ROW: fn() -> Id = || Id::unique("row");

fn at(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

#[test]
fn a_pointer_that_moves_onto_a_row_shows_after_the_rest_time_and_not_before() {
    let mut pointing = Pointing::default();
    assert_eq!(pointing.over(ROW(), 1, true, at(0)), Ready::Wait(REST));
    assert_eq!(pointing.over(ROW(), 2, false, at(60)), Ready::Wait(at(40)), "it has rested for 60 ms");
    assert_eq!(pointing.over(ROW(), 3, false, at(100)), Ready::Show);
    assert_eq!(pointing.over(ROW(), 4, true, at(120)), Ready::Show, "moving on the row does not start the wait again");
}

#[test]
fn a_still_pointer_under_a_row_that_appears_asks_for_nothing_until_it_moves() {
    let mut pointing = Pointing::default();
    assert_eq!(pointing.over(ROW(), 1, false, at(0)), Ready::Still);
    assert_eq!(pointing.over(ROW(), 2, false, at(5_000)), Ready::Still);
    assert_eq!(pointing.over(ROW(), 3, true, at(5_001)), Ready::Wait(REST), "the wait is from the move");
    assert_eq!(pointing.over(ROW(), 4, false, at(5_101)), Ready::Show);
}

#[test]
fn another_row_or_a_pass_without_this_one_starts_the_wait_again() {
    let mut pointing = Pointing::default();
    pointing.over(ROW(), 1, true, at(0));
    assert_eq!(pointing.over(Id::unique("other"), 2, true, at(200)), Ready::Wait(REST));
    assert_eq!(pointing.over(ROW(), 3, false, at(400)), Ready::Still, "the first row again, under a pointer that has not moved there");
    let mut pointing = Pointing::default();
    pointing.over(ROW(), 1, true, at(0));
    assert_eq!(pointing.over(ROW(), 9, false, at(400)), Ready::Still, "the menu was closed in between");
}
