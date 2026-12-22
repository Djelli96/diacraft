use super::*;

fn attrs(pairs: &[(&str, &str)]) -> RawAttrs {
    RawAttrs::from_pairs(pairs.iter().copied())
}

fn rel(pairs: &[(&str, &str)]) -> bool {
    attrs_refer(&attrs(pairs)).unwrap()
}

#[test]
fn a_relationship_attribute_is_found_by_its_namespace_and_not_its_prefix() {
    // Bound here: any prefix, in either form of the standard.
    assert!(rel(&[("xmlns:rel", NS_REL), ("rel:id", "rId1")]));
    assert!(rel(&[("xmlns:q", NS_REL), ("q:embed", "rId1")]));
    assert!(rel(&[("xmlns:s", NS_REL_STRICT), ("s:id", "rId1")]));
    assert!(rel(&[("xmlns:q", " http://purl.oclc.org/ooxml/officeDocument/relationships "), ("q:anything", "x")]));
    // Bound here to another namespace: not a relationship, even as `r:id`.
    assert!(!rel(&[("xmlns:r", "urn:other"), ("r:id", "7")]));
    // Not namespaced, or a declaration.
    assert!(!rel(&[("id", "5"), ("xmlns:r", NS_REL), ("xml:space", "preserve")]));
}

#[test]
fn a_prefix_bound_out_of_sight_is_judged_closed() {
    // `r` is the prefix the part's root and the part a copy is written into bind to the relationships namespace: whatever it is called after,
    // an attribute under it is a relationship.
    for local in ["id", "embed", "somethingelse", "x"] {
        assert!(rel(&[(&format!("r:{local}"), "v")]), "{local}");
    }
    // Another prefix: by the names the namespace defines, all ten.
    for local in REL_LOCALS {
        assert!(rel(&[(&format!("rel:{local}"), "v")]), "{local}");
    }
    assert!(!rel(&[("rel:name", "v"), ("foo:other", "v")]));
}

#[test]
fn the_four_names_of_the_second_edition_are_refused_under_an_unbound_prefix() {
    // `topLeft`, `topRight`, `bottomLeft` and `bottomRight`: the 2nd edition of ECMA-376 added them to the ten of the 1st.
    for local in ["topLeft", "topRight", "bottomLeft", "bottomRight"] {
        assert!(rel(&[(&format!("rel:{local}"), "v")]), "{local}, unbound");
        assert!(rel(&[("xmlns:q", NS_REL_STRICT), (&format!("q:{local}"), "v")]), "{local}, bound to the Strict namespace");
        assert!(!rel(&[("xmlns:q", "urn:other"), (&format!("q:{local}"), "v")]), "{local}, bound to another namespace");
    }
    assert!(REL_LOCALS_PENDING.iter().all(|name| !REL_LOCALS.contains(name)), "they are a list of their own: the ten are the 1st edition's");
}

#[test]
fn the_bindings_are_one_stack_taken_back_on_leaving_and_looked_up_by_prefix() {
    let outer = attrs(&[("xmlns:q", NS_REL)]);
    let inner = attrs(&[("xmlns:q", "urn:other")]);
    let mut scope = Scope::new();
    scope.enter(&outer).unwrap();
    assert!(scope.is_relationship("q:x"));
    let mark = scope.mark();
    scope.enter(&inner).unwrap();
    assert!(!scope.is_relationship("q:x"), "the nearest binding wins");
    scope.cut_back(mark);
    assert!(scope.is_relationship("q:x"), "and is taken back on leaving");
    scope.cut_back(0);
    assert!(!scope.is_relationship("q:x"));
}

#[test]
fn a_declaration_of_an_outer_element_only_adds_a_relationship_binding_and_never_lifts_the_closed_default() {
    // The element the model has a field for is written by a writer that need not give its declaration back at the same element, so what it
    // binds is good for adding a relationship, never for clearing one.
    let to_rel = attrs(&[("xmlns:q", NS_REL)]);
    let to_other_r = attrs(&[("xmlns:r", "urn:other"), ("xmlns:q", "urn:other")]);
    let mut scope = Scope::new();
    scope.enter_outer(&to_rel).unwrap();
    assert!(scope.is_relationship("q:custom"), "an outer binding to the namespace adds one");
    scope.cut_back(0);
    scope.enter_outer(&to_other_r).unwrap();
    for name in ["r:id", "r:whatever", "r:embed", "q:id", "q:link", "q:topLeft"] {
        assert!(scope.is_relationship(name), "{name}: bound to another namespace by an outer element, it is still the closed default");
    }
    assert!(!scope.is_relationship("q:custom") && !scope.is_relationship("foo:x"), "and nothing else becomes one");
    // The kept element's own declaration, which the copy carries, does lift it, and is taken back with its element.
    let own = attrs(&[("xmlns:r", "urn:third")]);
    let mark = scope.mark();
    scope.enter(&own).unwrap();
    assert!(!scope.is_relationship("r:id"), "declared on the kept element itself");
    scope.cut_back(mark);
    assert!(scope.is_relationship("r:id"));
    // An outer binding to the namespace is cleared by a nearer carried one.
    scope.cut_back(0);
    scope.enter_outer(&to_rel).unwrap();
    let nearer = attrs(&[("xmlns:q", "urn:other")]);
    scope.enter(&nearer).unwrap();
    assert!(!scope.is_relationship("q:custom"));
}

#[test]
fn the_declarations_are_capped_per_element_and_in_scope_before_anything_is_pushed() {
    let many: Vec<(String, String)> = (0..=MAX_XMLNS_PER_ELEMENT).map(|k| (format!("xmlns:p{k}"), format!("urn:{k}"))).collect();
    let too_many = RawAttrs::from_pairs(many.iter().map(|(a, b)| (a.as_str(), b.as_str())));
    assert_eq!(attrs_refer(&too_many), Err(TooManyBindings));
    let few: Vec<(String, String)> = (0..MAX_XMLNS_PER_ELEMENT).map(|k| (format!("xmlns:p{k}"), format!("urn:{k}"))).collect();
    let exactly = RawAttrs::from_pairs(few.iter().map(|(a, b)| (a.as_str(), b.as_str())));
    assert_eq!(attrs_refer(&exactly), Ok(false));
    // In scope: four elements of sixty-four fill 256, and the fifth is refused.
    let mut scope = Scope::new();
    for _ in 0..MAX_XMLNS_IN_SCOPE / MAX_XMLNS_PER_ELEMENT {
        scope.enter(&exactly).unwrap();
    }
    assert_eq!(scope.enter(&exactly), Err(TooManyBindings));
    assert_eq!(scope.mark(), MAX_XMLNS_IN_SCOPE, "nothing was pushed by the refused element");
}
