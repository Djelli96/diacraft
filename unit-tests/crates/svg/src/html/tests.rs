
#[test]
fn an_address_is_taken_only_of_the_schemes_a_click_follows_and_the_anchors_of_the_file() {
    for yes in ["https://example.org/a?b=1&c=2", "http://x.y", "ftp://h/f", "FTPS://h/f", "mailto:a@b.c?subject=hi", "#page-3", "#shape-3-17"] {
        assert!(allowed_href(yes), "{yes}");
    }
    for no in [
        "",
        "#",
        "javascript:alert(1)",
        "data:text/html,x",
        "file:///etc/passwd",
        "//host/x",
        "https://",
        "https://a b",
        "https://a\"b",
        "https://a<b",
        "https://a\\b",
        "https://a\u{7}b",
        "#a b",
        "#page_3",
        "mailto:",
    ] {
        assert!(!allowed_href(no), "{no:?}");
    }
    assert!(!allowed_href(&format!("https://{}", "a".repeat(9_000))));
}

#[test]
fn a_language_is_a_tag_of_letters_digits_and_hyphens() {
    assert_eq!(lang_attr(Some("pt-BR")), Some("pt-BR"));
    assert_eq!(lang_attr(Some(" en ")), Some("en"));
    let long = "a".repeat(40);
    for bad in ["", "9x", "en\"onload=1", "en US", long.as_str()] {
        assert_eq!(lang_attr(Some(bad)), None, "{bad:?}");
    }
    assert_eq!(lang_attr(None), None);
}

#[test]
fn a_long_cell_is_cut_where_a_character_ends() {
    let long = "é".repeat(MAX_CELL_CHARS + 5);
    let cut = cell(&long);
    assert_eq!(cut.chars().count(), MAX_CELL_CHARS + 1);
    assert!(cut.ends_with('…'));
    assert_eq!(cell("short"), "short");
}
