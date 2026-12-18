use super::*;

fn cost() -> InstanceCost {
    InstanceCost { first_model: 100, each_model: 10, first_memo: 1000, each_memo: 500, each_steps: 5 }
}

#[test]
fn the_instances_of_a_master_take_the_first_and_then_each_after_it() {
    let cost = cost();
    assert_eq!((cost.model_of(0), cost.model_of(1), cost.model_of(4)), (0, 100, 130));
    assert_eq!((cost.memo_of(0), cost.memo_of(1), cost.memo_of(4)), (0, 1000, 2500));
}

#[test]
fn the_memo_counts_no_more_instances_than_the_steps_are_enough_for() {
    let steps = Budget::DEFAULT_STEPS / 4;
    let cost = InstanceCost { each_steps: steps, ..cost() };
    assert_eq!(cost.memo_of(1_000_000), cost.memo_of(4));
}

#[test]
fn a_take_that_does_not_fit_takes_nothing() {
    let mut room = Allowance { limit: 4_000, model: 0, memo: vec![0, 0] };
    let on = BTreeMap::from([(0_usize, 4_u64)]);
    // 100 of the master, 130 of the instances and 2500 of memo.
    assert!(room.take(100, Some(&cost()), &on));
    assert_eq!((room.model, room.memo.clone()), (230, vec![2500, 0]));
    let other = BTreeMap::from([(1_usize, 2_u64)]);
    // The other page asks less than the first, so only the model counts for it: 230 + 210 + 2500 fit.
    assert!(room.take(100, Some(&cost()), &other));
    assert!(!room.take(1_100, None, &BTreeMap::new()));
    assert_eq!((room.model, room.memo.clone()), (440, vec![2500, 1500]));
}
