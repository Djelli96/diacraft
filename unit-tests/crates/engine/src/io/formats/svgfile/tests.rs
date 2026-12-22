use super::*;

#[test]
fn the_drawing_is_named_by_the_stem_in_any_case_and_a_name_of_nothing_else_keeps_it() {
    assert_eq!(stem_of("logo.svg"), "logo");
    assert_eq!(stem_of("Logo.SVGZ"), "Logo");
    assert_eq!(stem_of("a.svg.png"), "a.svg.png");
    assert_eq!(stem_of(".svg"), "");
}
