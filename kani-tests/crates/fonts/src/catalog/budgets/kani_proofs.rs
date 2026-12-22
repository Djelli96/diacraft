//! Kani proofs of the budgets of a font database: [`Budgets::take`], [`Budgets::take_ranges`] and [`Budgets::give_back`].
//!
//! The laws are those of one thread, for every counter, cap and amount. Kani has no second thread, so a compare-and-exchange never loses
//! to another, and each loop runs once. Where threads race, a lost exchange reads the counter again and the same law holds of what it read.

use std::sync::atomic::{AtomicU64, Ordering};

use super::Budgets;

/// Does `before + n` stay within `cap`, counted so that nothing overflows?
fn fits(before: u64, n: u64, cap: u64) -> bool {
    u128::from(before) + u128::from(n) <= u128::from(cap)
}

/// A take is made exactly when the total stays within the cap, adds the amount, and leaves the counter as it was when it is refused; so a
/// counter within its cap is never past it.
#[kani::proof]
#[kani::unwind(2)]
fn a_take_is_made_exactly_within_the_cap_and_a_refused_one_changes_nothing() {
    let (before, cap, n): (u64, u64, u64) = kani::any();
    let counter = AtomicU64::new(before);
    let taken = Budgets::take(&counter, cap, n);
    let after = counter.load(Ordering::Relaxed);
    assert!(taken == fits(before, n, cap));
    assert!(if taken { after.checked_sub(before) == Some(n) } else { after == before });
    assert!((before > cap) | (after <= cap));
    kani::cover!(taken & (after == cap) & (n > 0), "the last of the budget");
    kani::cover!(!taken & (before <= cap), "more than is left");
    kani::cover!(!taken & (cap == u64::MAX), "a total past the largest number");
    kani::cover!(!taken & (n == 0), "nothing more of a budget already passed");
}

/// The ranges kept are counted against the cap of the ranges, and no other counter moves.
#[kani::proof]
#[kani::unwind(2)]
fn ranges_are_taken_from_the_budget_of_ranges_alone() {
    let (held, index, before, cap, n): (u64, u64, u64, u64, u64) = kani::any();
    let budgets = Budgets {
        held: AtomicU64::new(held),
        index: AtomicU64::new(index),
        ranges: AtomicU64::new(before),
        ranges_cap: cap,
        held_cap: kani::any(),
        index_cap: kani::any(),
    };
    let taken = budgets.take_ranges(n);
    let after = budgets.ranges.load(Ordering::Relaxed);
    assert!(taken == fits(before, n, cap));
    assert!(if taken { after.checked_sub(before) == Some(n) } else { after == before });
    assert!((budgets.held() == held) & (budgets.indexed() == index));
    kani::cover!(taken & (n > 0), "ranges kept");
    kani::cover!(!taken, "ranges refused");
}

/// Giving back takes the amount off the counter, and more than it holds leaves 0.
#[kani::proof]
#[kani::unwind(2)]
fn giving_back_takes_the_amount_off_and_stops_at_0() {
    let (before, n): (u64, u64) = kani::any();
    let counter = AtomicU64::new(before);
    Budgets::give_back(&counter, n);
    let after = counter.load(Ordering::Relaxed);
    assert!(if n <= before { after.checked_add(n) == Some(before) } else { after == 0 });
    kani::cover!((n < before) & (n > 0), "a part given back");
    kani::cover!(n > before, "more given back than is held");
}

/// What was taken and is given back leaves the counter where it was.
#[kani::proof]
#[kani::unwind(2)]
fn a_take_given_back_leaves_the_counter_as_it_was() {
    let (before, cap, n): (u64, u64, u64) = kani::any();
    let counter = AtomicU64::new(before);
    let taken = Budgets::take(&counter, cap, n);
    if taken {
        Budgets::give_back(&counter, n);
    }
    assert!(counter.load(Ordering::Relaxed) == before);
    kani::cover!(taken & (n > 0) & (before > 0), "taken and given back");
}
