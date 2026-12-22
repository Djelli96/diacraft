//! A number of a call's `theme`.
use super::*;

/// `theme_number` of **every** whole number a call can give, of either sign: itself from 0 to [`THEME_NUMBER_MAX`], none past it and none below 0.
#[kani::proof]
fn a_theme_number_given_as_a_whole_number_is_taken_from_0_to_65535() {
    let n: u64 = kani::any();
    // A `Value` is dropped by glue that can call itself (an array, an object): the values here are numbers, and are let go of without it.
    let whole = std::mem::ManuallyDrop::new(Value::from(n));
    let got = theme_number(&whole);
    assert!(got == (n <= u64::from(THEME_NUMBER_MAX)).then_some(n as u32));
    let negative: i64 = kani::any();
    kani::assume(negative < 0);
    let negative = std::mem::ManuallyDrop::new(Value::from(negative));
    assert!(theme_number(&negative).is_none());
    kani::cover!(got == Some(THEME_NUMBER_MAX), "the largest");
    kani::cover!(got.is_none(), "past the largest");
}

/// `theme_number` of **every** number a call can give with a point (JSON holds finite numbers only): a whole number from 0 to [`THEME_NUMBER_MAX`] is taken as
/// itself, exactly; a fraction, a number below 0 and one past the largest are not.
#[kani::proof]
fn a_theme_number_given_with_a_point_is_taken_only_when_whole_and_from_0_to_65535() {
    let n: f64 = kani::any();
    kani::assume(n.is_finite());
    let Some(number) = serde_json::Number::from_f64(n) else { return };
    let value = std::mem::ManuallyDrop::new(Value::Number(number));
    let got = theme_number(&value);
    let whole_in_range = n.fract() == 0.0 && (0.0..=f64::from(THEME_NUMBER_MAX)).contains(&n);
    match got {
        Some(t) => {
            assert!(whole_in_range && f64::from(t) == n);
        }
        None => {
            assert!(!whole_in_range);
        }
    }
    kani::cover!(got == Some(0), "0");
    kani::cover!(n == 0.5, "a fraction");
    kani::cover!(n == 65_536.0, "past the largest");
}
