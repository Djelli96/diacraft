//! The share at which each of the five figures or stars of a rating fills ([`filled_from`]) is the middle of its fifth, above 0 and below
//! 1, each above the one before. Called: `filled_from(u8) -> f64` and `COUNT`.

use super::{COUNT, filled_from};

#[kani::proof]
fn each_figure_fills_from_the_middle_of_its_fifth() {
    let n: u8 = kani::any();
    kani::assume((1..=COUNT).contains(&n));
    let share = filled_from(n);
    assert!((share > 0.0) & (share < 1.0));
    assert!(share == f64::from(2 * n - 1) / 10.0);
    if n < COUNT {
        assert!(share < filled_from(n + 1));
    }
    kani::cover!(n == COUNT, "the fifth");
}
