use super::*;

#[test]
fn a_manual_clock_stands_still_until_it_is_advanced_and_clones_share_it() {
    let clock = Clock::manual();
    let same = clock.clone();
    assert!(clock.is_manual());
    assert_eq!(clock.now(), Duration::ZERO);
    std::thread::sleep(Duration::from_millis(5));
    assert_eq!(clock.now(), Duration::ZERO, "real time does not move it");
    same.advance(Duration::from_millis(150));
    assert_eq!(clock.now(), Duration::from_millis(150));
    clock.advance(Duration::MAX);
    clock.advance(Duration::from_secs(1));
    assert!(clock.now() >= Duration::from_secs(1), "an advance past the end is held there and does not wrap");
}

#[test]
fn a_ticking_clock_goes_the_same_step_further_each_time_it_is_read_on_any_machine() {
    let clock = Clock::ticking(Duration::from_millis(60));
    assert!(!clock.is_manual());
    let seen: Vec<Duration> = (0..4).map(|_| clock.now()).collect();
    assert_eq!(seen, [60, 120, 180, 240].map(Duration::from_millis), "a frame is 60 ms, whatever the machine does");
    clock.advance(Duration::from_secs(9));
    assert_eq!(clock.now(), Duration::from_millis(300), "and nothing else moves it");
}

#[test]
fn the_real_clock_goes_by_itself_and_cannot_be_advanced() {
    let clock = Clock::real();
    assert!(!clock.is_manual());
    let before = clock.now();
    clock.advance(Duration::from_secs(3600));
    std::thread::sleep(Duration::from_millis(2));
    assert!(clock.now() > before && clock.now() < Duration::from_secs(60), "an advance does nothing to the machine's clock");
}
