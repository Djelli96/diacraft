use super::*;

#[test]
fn a_charge_past_the_budget_is_refused_and_the_walk_stops() {
    let meter = Meter::new(10);
    assert!(meter.charge(4) && meter.charge(6));
    assert_eq!((meter.steps(), meter.exhausted(), meter.check()), (10, false, Ok(())));
    assert!(!meter.charge(1));
    assert_eq!((meter.exhausted(), meter.check()), (true, Err(Stop)));
    assert!(!meter.charge(usize::MAX), "a charge that overflows is past the budget, and does not wrap");
    assert_eq!(meter.steps(), u64::MAX);
}
