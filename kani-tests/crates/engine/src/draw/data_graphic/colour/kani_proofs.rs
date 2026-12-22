//!
//! Called: `offered_hue(usize) -> f64`, `offered(usize) -> (Rgb, Rgb)` and [`MAX_ASSIGNMENTS`].
#[kani::proof]
#[kani::unwind(64)]
fn the_hues_step_by_45_degrees_and_then_by_halves_up_to_row_256() {
    let n: usize = kani::any();
    kani::assume((1..=MAX_ASSIGNMENTS).contains(&n));
    let at = n - 1;
    let want = if at < 8 {
        45.0 * at as f64
    } else {
        // Round `k` holds the rows from `8 * 2^k` to `16 * 2^k` (from 0); `x` is the place in it.
        let k = usize::BITS - 1 - at.leading_zeros() - 3;
        let x = at - (8 << k);
        (45 * (2 * x + 1)) as f64 / f64::from(2_u32 << k)
    };
    assert!(offered_hue(n) == want);
    assert!((offered_hue(9) == 22.5) & (offered_hue(17) == 11.25) & (offered_hue(33) == 5.625));
    kani::cover!(n == 8, "the last of the first eight");
    kani::cover!(n == 16, "the last of the second round");
    kani::cover!(n == MAX_ASSIGNMENTS, "the last row of a table");
}

#[kani::proof]
#[kani::unwind(64)]
fn no_two_rows_up_to_256_share_a_hue() {
    let (n, m): (usize, usize) = (kani::any(), kani::any());
    kani::assume((1 <= n) & (n < m) & (m <= MAX_ASSIGNMENTS));
    assert!(offered_hue(n) != offered_hue(m));
    kani::cover!((n == 1) & (m == 9), "the first two rounds");
}

#[kani::proof]
#[kani::unwind(64)]
fn a_row_before_2_to_the_53_has_a_hue_from_0_up_to_360() {
    let n: usize = kani::any();
    kani::assume(n < 1 << 53);
    let hue = offered_hue(n);
    assert!((hue >= 0.0) & (hue < 360.0));
    kani::cover!(n == (1 << 53) - 1, "the last row before 2^53");
    kani::cover!(n == 0, "row 0, which is row 1");
}

/// The hue is from 0 up to 360 for every `usize`.
#[kani::proof]
#[kani::unwind(64)]
fn every_row_has_a_hue_from_0_up_to_360() {
    let n: usize = kani::any();
    let hue = offered_hue(n);
    assert!((hue >= 0.0) & (hue < 360.0));
}

#[kani::proof]
#[kani::unwind(64)]
fn any_row_is_offered_without_a_panic() {
    let n: usize = kani::any();
    let (base, seen) = offered(n);
    kani::cover!(n == usize::MAX, "the last usize");
    kani::cover!((base.0 > 0) & (seen.1 == 0), "some row");
}
