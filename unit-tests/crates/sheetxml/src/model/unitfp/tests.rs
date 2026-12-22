use super::*;

fn el(name: &str, attrs: &[(&str, &str)], children: Vec<Node>) -> El {
    El { name: name.to_owned(), attrs: attrs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(), children }
}

fn none(_: &str) -> Option<Stamp> {
    None
}

#[test]
fn the_fingerprint_of_a_unit_is_of_its_content_and_not_of_its_name_its_prefix_its_declarations_or_its_layout() {
    let cell = |v: &str| Node::El(el("d:Cell", &[("N", "A"), ("V", v)], vec![]));
    let unit = el("d:Section", &[("N", "U")], vec![cell("1")]);
    let base = fingerprint(&unit, &none);
    // The unit's own name and fingerprint, a prefix, a declaration, layout and a comment are no part of it.
    let named = el("d:Section", &[("N", "U"), ("def", "7"), ("fp", "0123456789abcdef"), ("xmlns:z", "urn:z")], vec![cell("1")]);
    assert_eq!(fingerprint(&named, &none), base);
    let other_prefix = el(
        "x:Section",
        &[("N", "U")],
        vec![Node::El(el("x:Cell", &[("N", "A"), ("V", "1")], vec![])), Node::Text("\n  ".to_owned()), Node::Comment("c".to_owned())],
    );
    assert_eq!(fingerprint(&other_prefix, &none), base);
    // What is in it: a value, an attribute, a child, an order, a text, a name of a nested element's own.
    for changed in [
        el("d:Section", &[("N", "U")], vec![cell("2")]),
        el("d:Section", &[("N", "V")], vec![cell("1")]),
        el("d:Section", &[("N", "U")], vec![cell("1"), cell("1")]),
        el("d:Section", &[("N", "U")], vec![]),
        el("d:Section", &[("N", "U")], vec![cell("1"), Node::Text("x".to_owned())]),
        el("d:Section", &[("N", "U"), ("IX", "1")], vec![cell("1")]),
        el("d:Row", &[("N", "U")], vec![cell("1")]),
    ] {
        assert_ne!(fingerprint(&changed, &none), base, "{changed:?}");
    }
    // The `def` of a unit inside the unit is content.
    let inner = |name: &str| el("d:sheet", &[], vec![Node::El(el("d:Section", &[("N", "U"), ("def", name)], vec![]))]);
    assert_ne!(fingerprint(&inner("1"), &none), fingerprint(&inner("2"), &none));
}

#[test]
fn a_same_inside_a_unit_is_the_fingerprint_of_the_unit_it_names_and_a_name_that_is_not_known_is_another_thing() {
    let same = |of: &str| el("d:sheet", &[], vec![Node::El(el("d:same", &[("of", of)], vec![]))]);
    let (a, b) = (Digest::new("x").text("a").finish(), Digest::new("x").text("b").finish());
    let table = [("1", a), ("2", b), ("3", a)];
    let by = |n: &str| table.iter().find(|(k, _)| *k == n).map(|(_, v)| *v);
    let fp = |of: &str| fingerprint(&same(of), &by);
    assert_eq!(fp("1"), fp("3"), "two names for one unit's fingerprint are one thing");
    assert_ne!(fp("1"), fp("2"), "a unit that names another is what that one is");
    assert_ne!(fp("1"), fp("9"), "a name that names nothing is not a unit");
    assert_eq!(fp("8"), fp("9"));
}
