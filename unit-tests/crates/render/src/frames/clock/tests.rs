use super::*;

#[test]
fn a_stepping_clock_moves_by_its_step_at_each_reading_and_stops_at_the_end_of_its_count() {
    let clock = Clock::stepping(Duration::from_secs(3_600));
    let first = clock.now();
    assert_eq!(first, Duration::from_secs(3_600));
    assert_eq!(clock.since(first), Duration::from_secs(3_600), "the next reading is a step later");
    // A copy reads the same clock.
    let copy = clock.clone();
    assert_eq!(copy.now(), Duration::from_secs(3 * 3_600));
    // A step past what the count holds stops at its end, and never goes round to an earlier time.
    let far = Clock::stepping(Duration::MAX);
    assert_eq!(far.now(), Duration::from_nanos(u64::MAX));
    assert_eq!(far.now(), Duration::from_nanos(u64::MAX));
    assert_eq!(far.since(Duration::from_nanos(u64::MAX)), Duration::ZERO);
}

#[test]
fn the_system_clock_does_not_go_back() {
    let clock = Clock::system();
    let first = clock.now();
    assert!(clock.now() >= first);
    assert_eq!(clock.since(Duration::MAX), Duration::ZERO, "a reading after now is no time ago");
}
