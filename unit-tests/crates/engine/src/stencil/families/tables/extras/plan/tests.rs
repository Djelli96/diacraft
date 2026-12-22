use super::*;

#[test]
fn a_length_in_braces_follows_the_drop_scale() {
    assert_eq!(expand("Width-{5}"), format!("Width-(5 mm*{FACTOR})"));
    assert_eq!(expand("{-2.5}*2+{1}"), format!("(-2.5 mm*{FACTOR})*2+(1 mm*{FACTOR})"));
    assert_eq!(expand("Width*0.5"), "Width*0.5");
    assert_eq!(expand("a{b"), "a{b");
}
