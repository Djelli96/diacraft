//! Kani proofs of how a number is typed (`properties.rs`). Their list is in the crate's `kani_proofs.rs`.

use super::whole;

/// For every number: it is whole in 32 bits only as the very number it was, and every number of 32 bits is.
#[kani::proof]
fn a_number_is_whole_only_when_32_bits_hold_it() {
    let number: f64 = kani::any();
    if let Some(n) = whole(number) {
        assert!(f64::from(n) == number);
        kani::cover!(n < 0, "a number below 0");
    } else {
        kani::cover!(number == 2_147_483_648.0, "a whole number past 32 bits");
        kani::cover!(number == 0.5, "a number that is not whole");
        kani::cover!(number.is_nan(), "no number");
    }
    let n: i32 = kani::any();
    assert!(whole(f64::from(n)) == Some(n));
}
