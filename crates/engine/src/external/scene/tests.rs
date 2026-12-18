use super::*;

#[test]
fn a_scene_is_claimed_by_its_type_alone() {
    for yes in [
        r#"{"type":"excalidraw","version":2,"elements":[]}"#,
        "\u{FEFF}  {\"elements\":[],\"type\":\"excalidraw/clipboard\"}",
        r#"{"type":"excalidraw-api/clipboard","elements":[]}"#,
    ] {
        assert!(is_scene(yes.as_bytes()), "{yes}");
    }
    for no in [
        r#"{"type":"excalidrawlib","libraryItems":[]}"#,
        r#"{"type":"other"}"#,
        r#"{"elements":[]}"#,
        r#"["excalidraw/clipboard"]"#,
        "a note about {\"type\":\"excalidraw\"}",
        "{ not json",
        "",
    ] {
        assert!(!is_scene(no.as_bytes()), "{no}");
    }
}

#[test]
fn a_scene_past_the_cap_is_refused_before_it_is_read() {
    let mut big = r#"{"type":"excalidraw/clipboard","elements":[]}"#.to_owned();
    big.push_str(&" ".repeat(MAX_SCENE_BYTES));
    let words = read(&big).unwrap_err();
    assert_eq!(words, "the scene is larger than the 64 MiB a paste takes");
}
