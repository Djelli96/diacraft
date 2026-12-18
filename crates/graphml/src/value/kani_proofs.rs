//! The whole numbers of a value.

use super::{EXACT, is_exact};

/// A whole number that is kept as a number is the number the file has.
#[kani::proof]
fn a_whole_number_that_is_kept_loses_no_digit() {
    let n: i64 = kani::any();
    let kept = is_exact(n);
    if kept {
        assert_eq!((n as f64) as i64, n);
    }
    kani::cover!(kept && n.unsigned_abs() == EXACT, "the largest");
    kani::cover!(!kept, "one past it");
}
