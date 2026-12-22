use super::*;

#[test]
fn the_names_are_sorted_once_each_and_every_prefix_has_a_namespace() {
    assert!(NAMES.windows(2).all(|pair| pair[0] < pair[1]), "sorted and unique");
    for name in NAMES {
        let (prefix, local) = name.split_once(':').unwrap();
        assert!(NAMESPACES.iter().any(|(p, _)| *p == prefix), "{name}");
        assert!(!local.is_empty() && local.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.')), "{name}");
    }
    let mut uris: Vec<&str> = NAMESPACES.iter().map(|(_, u)| *u).collect();
    uris.sort_unstable();
    uris.dedup();
    assert_eq!(uris.len(), NAMESPACES.len(), "one prefix for each namespace");
}

#[test]
fn a_name_is_shown_by_its_namespace_and_only_when_listed() {
    let draw = "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0";
    assert_eq!(label(Some(draw), "custom-shape"), "draw:custom-shape");
    assert_eq!(label(Some(draw), "g"), "draw:g");
    assert_eq!(label(Some(draw), "MyPassword"), UNLISTED);
    assert_eq!(label(Some("urn:example:x"), "custom-shape"), UNLISTED);
    assert_eq!(label(None, "custom-shape"), UNLISTED);
    assert_eq!(label(Some(XML), "id"), "xml:id");
    // The first and the last of the list, and names between two of it.
    assert_eq!(label(Some(NAMESPACES[0].1), "config-item"), "config:config-item");
    assert_eq!(label(Some(XML), "lang"), UNLISTED);
    assert_eq!(label(Some(draw), "custom-shapes"), UNLISTED);
}
