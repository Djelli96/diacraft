use super::*;

#[test]
fn white_space_collapses_unless_preserved() {
    let mut after = true;
    assert_eq!(spaced("\n  Hello \t\n  world ", false, &mut after), "Hello world ");
    assert!(after);
    assert_eq!(spaced("  again", false, &mut after), "again", "the space before it counts");
    let mut after = true;
    assert_eq!(spaced("  a\n\tb  ", true, &mut after), "  a  b  ");
    assert_eq!(spaced("a\u{1}\u{7f}b", false, &mut after), "ab", "controls are dropped");
}

#[test]
fn a_width_follows_the_kind_of_letter() {
    let thin = width("iiii", 10.0, false, None);
    let wide = width("WWWW", 10.0, false, None);
    assert!(thin < width("abcd", 10.0, false, None) && wide > width("abcd", 10.0, false, None));
    assert!((width("iiii", 10.0, false, Some("DejaVu Sans Mono")) - width("WWWW", 10.0, false, Some("DejaVu Sans Mono"))).abs() < 1e-9);
    assert!(width("漢字", 10.0, false, None) > width("ab", 10.0, false, None));
    assert_eq!(width("a\u{301}", 10.0, false, None), width("a", 10.0, false, None), "a combining mark takes no room");
    assert!(width("abc", 10.0, true, None) > width("abc", 10.0, false, None));
}
