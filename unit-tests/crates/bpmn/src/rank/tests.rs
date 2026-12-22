use super::*;

#[test]
fn a_rank_is_the_length_of_the_longest_chain() {
    assert_eq!(ranks(5, &[(0, 1), (1, 2), (0, 2), (2, 3)]), [0, 1, 2, 3, 0]);
    // In the other order of steps and of flows.
    assert_eq!(ranks(4, &[(1, 0), (2, 0), (3, 2), (2, 1)]), [3, 2, 1, 0]);
}

#[test]
fn the_flow_that_closes_a_cycle_is_left_out() {
    assert_eq!(ranks(3, &[(0, 1), (1, 2), (2, 0)]), [0, 1, 2]);
    assert_eq!(ranks(2, &[(0, 0), (0, 1), (1, 1)]), [0, 1]);
    // The walk starts where no flow enters, whatever the order: 2 leads into the cycle of 0 and 1.
    assert_eq!(ranks(3, &[(0, 1), (1, 0), (2, 1)]), [2, 1, 0]);
}

#[test]
fn a_flow_to_no_step_is_passed_over() {
    assert_eq!(ranks(2, &[(0, 7), (7, 1), (0, 1)]), [0, 1]);
    assert!(ranks(0, &[(0, 0)]).is_empty());
}

#[test]
fn a_long_chain_does_not_recurse() {
    let flows: Vec<(usize, usize)> = (1..50_000).map(|at| (at - 1, at)).collect();
    assert_eq!(ranks(50_000, &flows).last(), Some(&49_999));
}
