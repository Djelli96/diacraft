use diacraft_container::xml::scan::tag_attributes;

use super::*;

/// Goes to the tag `tag` at `depth`.
fn enter(scopes: &mut Scopes, depth: usize, tag: &str) -> Vec<AttrSpan> {
    let mut attrs = Vec::new();
    tag_attributes(tag.as_bytes(), 0, tag.len(), &mut attrs).unwrap();
    scopes.enter(tag.as_bytes(), depth, &attrs);
    attrs
}

#[test]
fn a_prefix_is_what_the_nearest_element_around_binds_it_to() {
    let mut scopes = Scopes::default();
    let draw = "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0";
    let root = format!(r#"<d:document xmlns:d="{draw}" xmlns:s="http://www.w3.org/2000/svg" xmlns:x="urn:made:up" xmlns="{draw}">"#);
    enter(&mut scopes, 0, &root);
    assert_eq!(scopes.element("d:page"), (Ns::Draw, "page"));
    assert_eq!(scopes.element("page"), (Ns::Draw, "page"));
    assert_eq!(scopes.attribute("s:x"), (Ns::Svg, "x"));
    assert_eq!(scopes.attribute("x"), (Ns::None, "x"));
    assert_eq!(scopes.element("x:page"), (Ns::None, "page"));
    // Another binding holds in its element and in those in it.
    enter(&mut scopes, 1, r#"<d:page xmlns:d="urn:made:up">"#);
    assert_eq!(scopes.element("d:page"), (Ns::Other, "page"));
    enter(&mut scopes, 2, "<a>");
    assert_eq!(scopes.element("d:page"), (Ns::Other, "page"));
    enter(&mut scopes, 1, "<a>");
    assert_eq!(scopes.element("d:page"), (Ns::Draw, "page"));
}

#[test]
fn the_value_of_an_attribute_is_the_text_between_its_quotes() {
    let mut scopes = Scopes::default();
    let tag = r#"<a xmlns:s="http://www.w3.org/2000/svg" x="1" s:x='2cm'/>"#;
    let attrs = enter(&mut scopes, 0, tag);
    assert_eq!(scopes.value(tag.as_bytes(), &attrs, (Ns::Svg, "x")), Some("2cm"));
    assert_eq!(scopes.value(tag.as_bytes(), &attrs, (Ns::Svg, "y")), None);
}

/// Each binding ends with its element, however many a prefix has.
#[test]
fn many_bindings_of_one_prefix_end_one_after_the_other() {
    let mut scopes = Scopes::default();
    let uris = ["urn:oasis:names:tc:opendocument:xmlns:drawing:1.0", "http://www.w3.org/2000/svg", "urn:made:up"];
    let spaces = [Ns::Draw, Ns::Svg, Ns::Other];
    for depth in 0..99 {
        enter(&mut scopes, depth, &format!(r#"<a xmlns:p="{}">"#, uris[depth % 3]));
    }
    for depth in (1..99).rev() {
        enter(&mut scopes, depth, "<b>");
        assert_eq!(scopes.element("p:a").0, spaces[(depth - 1) % 3], "{depth}");
    }
    enter(&mut scopes, 0, "<b>");
    assert_eq!(scopes.element("p:a").0, Ns::None);
}
