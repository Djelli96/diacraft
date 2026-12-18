use diacraft_container::xml::parse;

use super::*;

fn gathered(text: &str) -> (Arc<str>, bool) {
    let root = parse(text.as_bytes()).unwrap();
    let mut gathered = Gathered::new();
    gathered.push_text_of(&root);
    let is_cut = gathered.is_cut;
    (gathered.finish(), is_cut)
}

#[test]
fn text_is_what_stands_in_an_element_with_its_markup_left_out() {
    assert_eq!(gathered("<d>one <b>two</b><!-- no -->\n<![CDATA[<three>]]></d>"), ("one two\n<three>".into(), false));
    assert_eq!(gathered("<d/>"), ("".into(), false));
}

#[test]
fn a_text_is_cut_at_the_limit_by_its_characters() {
    for more in ["x", "é"] {
        let whole = more.repeat(MAX_TEXT_CHARS);
        assert_eq!(gathered(&format!("<d>{whole}</d>")), (whole.as_str().into(), false));
        assert_eq!(gathered(&format!("<d>{whole}<b/>y</d>")), (whole.as_str().into(), true));
        assert_eq!(gathered(&format!("<d>{whole}{whole}</d>")), (whole.as_str().into(), true));
    }
}

#[test]
fn white_space_says_nothing() {
    let says = |text: &str| says_something(&parse(text.as_bytes()).unwrap());
    assert!(!says("<c> \n </c>") && !says("<c><b/></c>") && says("<c><b>x</b></c>") && says("<c><![CDATA[1]]></c>"));
}
