use super::*;

#[test]
fn a_file_name_or_an_address_is_found_by_its_words() {
    for text in [
        "diagram1.png",
        "logo.SVG",
        "see www.example.org",
        "https://example.org/x)",
        "photo.jpeg.",
        "map.png too",
        "a.b.vsdx,",
        "FILE:/x",
        "x.diacraft",
    ] {
        assert!(is_file_or_address(text), "{text}");
    }
    for text in ["", "Release 2.0", "e.g. a pump", "Pump.", ".png", "Version 3.vsdx-tool", "png", "a png", "http", "pdf.", "wwwx.example"] {
        assert!(!is_file_or_address(text), "{text}");
    }
}

#[test]
fn a_default_page_name_is_page_and_digits() {
    for (name, name_u) in
        [("Page-3", None), ("Page-1-2", None), ("Seite-4", Some("Page-4")), ("Page-12", Some("Overview")), ("Pagina-7", Some("Page-7"))]
    {
        assert!(has_default_name(name, name_u), "{name} {name_u:?}");
    }
    for (name, name_u) in [
        ("Overview", Some("Page-1")),
        ("Page 3", None),
        ("Page-3a", None),
        ("Page-", None),
        ("Page--1", None),
        ("Plan-A-4", Some("Page-4")),
        ("Seite-4", Some("Page-4-1")),
        ("Seite-4", None),
        ("Seite 5-4", Some("Page-4")),
        ("page-3", None),
    ] {
        assert!(!has_default_name(name, name_u), "{name} {name_u:?}");
    }
}

#[test]
fn a_link_with_no_description_or_only_its_address_is_a_fault() {
    assert!(link_fault("https://example.org", "", ""));
    assert!(link_fault("https://example.org", "", " HTTPS://EXAMPLE.ORG "));
    assert!(link_fault("", "Page-2", "  "));
    assert!(!link_fault("https://example.org", "", "Product page"));
    assert!(!link_fault("", "", ""));
    assert!(!link_fault(" ", "\t", "x"));
    assert!(!link_fault("", "Page-2", "Page-2"), "the rule compares the description with the address only");
}
