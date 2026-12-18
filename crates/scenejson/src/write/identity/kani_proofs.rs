//! The seed of an element: from a drawn number, and from a drawing that kept one.
use super::*;

/// For **every** drawn number: the seed is from 1 to the largest.
#[kani::proof]
fn a_drawn_seed_is_never_none() {
    let seed = seed(kani::any());
    assert!((1..=MOST).contains(&seed));
    kani::cover!(seed == 1, "the least");
    kani::cover!(seed == MOST, "the largest");
}

/// For **every** number a drawing holds, one that is none among them: a seed is given back exactly when it is a whole one from 1 to the largest, and as it is.
#[kani::proof]
fn a_kept_seed_is_given_back_as_it_is_or_not_at_all() {
    let held: f64 = kani::any();
    match kept_seed(held) {
        Some(seed) => {
            assert!((1..=MOST).contains(&seed) && seed as f64 == held);
        }
        None => {
            assert!(!(held >= 1. && held <= MOST as f64 && held == held.trunc()));
        }
    }
    kani::cover!(kept_seed(held) == Some(2_147_483_647), "the largest is kept");
    kani::cover!(held.is_nan(), "what is no number");
}
