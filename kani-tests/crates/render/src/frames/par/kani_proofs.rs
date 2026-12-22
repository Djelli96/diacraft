//! Kani harnesses for the pixels a band's context holds for masked layers ([`masked_pixels`]).

use super::*;

/// A layer of any box, its four sides any numbers at all, and any count of pixels.
fn any_layer() -> (Rect, u64) {
    (Rect { x0: kani::any(), y0: kani::any(), x1: kani::any(), y1: kani::any() }, kani::any())
}

/// [`masked_pixels`] of `N` layers of any boxes and counts, for **every** band: exactly the pixels of the layers that reach the band's rows and twice the largest of those,
/// or the largest number where that passes it, so it never wraps and is never more than all the layers' own with twice their largest.
macro_rules! masked_pixels_law {
    ($($name:ident: $n:literal, $unwind:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::unwind($unwind)]
            fn $name() {
                masked_pixels_law::<$n>();
            }
        )*
    };
}

masked_pixels_law! {
    a_band_holds_the_pixels_of_one_layer_that_reaches_it_three_times: 1, 3,
    a_band_holds_the_pixels_of_two_layers_that_reach_it_and_twice_the_largest: 2, 4,
    a_band_holds_the_pixels_of_three_layers_that_reach_it_and_twice_the_largest: 3, 5,
fn masked_pixels_law<const N: usize>() {
    let layers: [(Rect, u64); N] = std::array::from_fn(|_| any_layer());
    let band: (u16, u16) = (kani::any(), kani::any());
    let got = masked_pixels(&layers, band);
    let (top, bottom) = (f64::from(band.0), f64::from(band.1));
    let (mut kept, mut largest, mut all, mut largest_of_all) = (0_u128, 0_u128, 0_u128, 0_u128);
    let mut reaching = 0_usize;
    for (b, pixels) in &layers {
        let pixels = u128::from(*pixels);
        all += pixels;
        largest_of_all = largest_of_all.max(pixels);
        if !b.x0.is_nan() & !b.x1.is_nan() & (b.y1 >= top) & (b.y0 <= bottom) {
            reaching += 1;
            kept += pixels;
            largest = largest.max(pixels);
        }
    }
    let exact = kept + 2 * largest;
    assert!(u128::from(got) == exact.min(u128::from(u64::MAX)));
    assert!(u128::from(got) <= all + 2 * largest_of_all);
    kani::cover!((reaching == N) & (got > 0) & (got < u64::MAX), "every layer reaches the band");
    kani::cover!((reaching == 0) & (all > 0), "no layer reaches the band");
    kani::cover!(exact > u128::from(u64::MAX), "pixels past the largest number");
}

}

/// [`masked_pixels`] of no layers is nothing, for every band.
#[kani::proof]
#[kani::unwind(2)]
fn a_band_holds_nothing_for_no_layers() {
    assert!(masked_pixels(&[], (kani::any(), kani::any())) == 0);
}
