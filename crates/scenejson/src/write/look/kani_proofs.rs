//! A transparency as an opacity in percent, and as the alpha of a colour.
use super::*;

/// For **every** transparency from 0 to 1: the opacity is from 0 to 100 and within half a percent of what is left, and the alpha from 0 to 255 and within half a step of it.
#[kani::proof]
fn an_opacity_and_an_alpha_are_the_nearest() {
    let transparency: f64 = kani::any();
    kani::assume((0. ..=1.).contains(&transparency));
    let left = 1. - transparency;
    let percent = opacity(transparency);
    assert!(percent <= 100);
    assert!((f64::from(percent) - 100. * left).abs() <= 0.5);
    let step = alpha(transparency);
    assert!((f64::from(step) - 255. * left).abs() <= 0.5);
    kani::cover!((percent == 60) & (step == 153), "two fifths see-through");
    kani::cover!((percent == 100) & (step == 254), "nearly opaque");
}

/// For **every** number, one that is none among them: the transparency held is from 0 to 1.
#[kani::proof]
fn a_transparency_is_held_within_its_range() {
    let held = held(kani::any());
    assert!((0. ..=1.).contains(&held));
    kani::cover!((held > 0.25) & (held < 0.5), "a transparency is kept");
}
