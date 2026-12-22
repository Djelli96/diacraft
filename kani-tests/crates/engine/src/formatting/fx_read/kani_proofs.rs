//! Kani harnesses for a table number an effect cell gives ([`table`]): the bevel types, materials and lights a file's cells hold.

use super::*;

/// [`table`], for **every** number a cell holds: the byte it rounds to (a half away from zero), 0 for a number below a half and for one that is no finite number, and 255
/// for one at or past 254.5; it never panics. Two-sided: every number within a half below a byte and short of a half above it gives that byte.
#[kani::proof]
fn a_cells_number_gives_the_table_number_it_rounds_to_capped_at_a_byte_and_none_gives_zero() {
    let n: f64 = kani::any();
    let k: u8 = kani::any();
    let byte = f64::from(k);
    let got = table(n);
    if byte - 0.5 <= n && n < byte + 0.5 {
        assert!(got == k);
    }
    if !n.is_finite() || n < 0.5 {
        assert!(got == 0);
    }
    if n.is_finite() && n >= 254.5 {
        assert!(got == 255);
    }
    kani::cover!((got == 255) & (n > 1.0e6), "a number past the table is capped");
    kani::cover!((got == 0) & (n < -1.0), "a number below 0");
    kani::cover!((got == 7) & (n != 7.0), "a number that is not whole");
}
