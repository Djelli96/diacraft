use super::restored_code;

/// A code of jumps comes back as it is; anything else is Horizontal Lines.
#[test]
fn the_code_given_back_is_the_roots_when_it_is_a_code_of_jumps_and_else_1() {
    for code in 1..=5_u32 {
        assert_eq!(restored_code(Some(f64::from(code))), code);
    }
    for held in [None, Some(0.0), Some(6.0), Some(2.5), Some(-1.0), Some(f64::NAN), Some(f64::INFINITY), Some(1.0e300)] {
        assert_eq!(restored_code(held), 1, "{held:?}");
    }
}
