use super::cells_give_dash;

#[test]
fn the_cells_give_a_dash_of_diacraft_when_the_pattern_and_the_form_of_the_cap_are_its_names() {
    // The round form: the pattern is the name's and the cap is not the flat one (round, square, or none stated).
    for cap in [None, Some(0.0), Some(2.0), Some(f64::NAN)] {
        assert!(cells_give_dash((4, false), Some(4.0), cap), "{cap:?}");
        assert!(!cells_give_dash((4, true), Some(4.0), cap), "a flat name under {cap:?}");
    }
    // The flat form: the cap is `LineCap` 1.
    assert!(cells_give_dash((4, true), Some(4.0), Some(1.0)));
    assert!(!cells_give_dash((4, false), Some(4.0), Some(1.0)), "a round name under a flat cap");
    // Another pattern, no pattern (a style that says no stroke) and a pattern that is no number give none.
    for pattern in [Some(5.0), Some(1.0), Some(0.0), Some(4.5), None, Some(f64::NAN)] {
        assert!(!cells_give_dash((4, false), pattern, None), "{pattern:?}");
    }
}
