use super::*;

#[test]
fn only_the_formulas_that_glue_writes_hold_an_end_on_a_line() {
    let (x, y) = (held_formula(7, "X", "0.4"), held_formula(7, "Y", "0.4"));
    assert_eq!(held_on(&x, &y), Some(7));
    for share in ["0", "1", "0.333333333333"] {
        assert_eq!(held_on(&held_formula(3, "X", share), &held_formula(3, "Y", share)), Some(3), "{share}");
    }
    for share in ["1.5", "-0.1", "nan", "inf", "0.4+0", "Width"] {
        assert_eq!(held_on(&held_formula(3, "X", share), &held_formula(3, "Y", share)), None, "{share}");
    }
    assert_eq!(held_on(&x, &held_formula(8, "Y", "0.4")), None, "another line");
    assert_eq!(held_on(&x, &held_formula(7, "Y", "0.5")), None, "another share");
    assert_eq!(held_on(&y, &x), None);
    assert_eq!(held_on("Sheet.x!BeginX", "Sheet.x!BeginY"), None);
    assert_eq!(held_on("", ""), None);
}
