//! Kani proofs of a text piece's length along the baseline, beside the piece: the saturating sum of its advances.

use super::*;

/// The most advances the harness gives a piece: a sum of so few `i32` never passes an `i64`.
const MOST: usize = 6;

/// `Piece::length` of **any** piece of up to six advances, each any `i32`: the plain sum of the advances, never a saturated or wrapped one,
/// whatever their signs.
#[kani::proof]
#[kani::unwind(8)]
fn a_piece_s_length_is_the_plain_sum_of_its_advances() {
    let advances: [i32; MOST] = kani::any();
    let n: usize = kani::any();
    kani::assume(n <= MOST);
    let piece = Piece { at: [0, 0], units: Vec::new(), advances: advances[..n].to_vec(), bounds: [0; 4] };
    let mut want = 0i64;
    for a in &advances[..n] {
        want += i64::from(*a);
    }
    let length = piece.length();
    assert!(length == want);
    let (four_most, four_least) = (4 * i64::from(i32::MAX), 4 * i64::from(i32::MIN));
    kani::cover!((n == MOST) & (length > four_most), "a length past four of the largest advances");
    kani::cover!((n == MOST) & (length < four_least), "a length below four of the least");
    kani::cover!((n == 0) & (length == 0), "a piece of no advances");
}
