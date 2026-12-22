use super::*;

#[test]
fn the_spinner_keeps_the_interval_from_one_minute_to_a_day() {
    assert_eq!((stepped(60, true), stepped(60, false)), (61, 59));
    assert_eq!((stepped(0, true), stepped(0, false), stepped(1, false)), (1, 1, 1));
    assert_eq!((stepped(MOST_INTERVAL, true), stepped(MOST_INTERVAL, false)), (MOST_INTERVAL, MOST_INTERVAL - 1));
    assert_eq!((stepped(u32::MAX, true), stepped(u32::MAX, false)), (MOST_INTERVAL, MOST_INTERVAL));
}
