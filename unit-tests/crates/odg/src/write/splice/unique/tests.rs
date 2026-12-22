use super::*;

fn run(part: &str) -> Result<(), WriteError> {
    check_part("content.xml", part.as_bytes(), &Limits::default(), &mut WriteWork::default())
}

fn why(r: Result<(), WriteError>) -> String {
    match r {
        Err(WriteError::SelfCheck(words)) => words,
        other => panic!("expected a refusal of the check, got {other:?}"),
    }
}

#[test]
fn a_part_whose_tags_name_each_attribute_once_passes() {
    assert!(run(r#"<a xmlns="urn:a" xmlns:p="urn:p" xmlns:q="urn:p" p:x="1" q:x="2" x="3"><b/><b p:x="1"/><c><d x="1" y="1"/></c></a>"#).is_ok());
    assert!(run("<?xml version=\"1.0\"?>\n<!-- a --><a><b x=\"1\" y=\"x\"/>text<c/></a>").is_ok());
    assert!(run("<a/>").is_ok());
}

#[test]
fn a_start_tag_that_names_an_attribute_twice_is_refused_in_words_that_say_which_part_and_what() {
    for part in [r#"<a x="1" x="2"/>"#, r#"<a><b p:x="1" y="2" p:x="1"></b></a>"#, r#"<a><b/><c><d y="2" z="3" y="4"/></c></a>"#] {
        let words = why(run(part));
        assert!(words.contains("content.xml") && words.contains("names one attribute twice"), "{part}: {words}");
    }
}

#[test]
fn a_start_tag_that_declares_a_prefix_twice_is_refused_in_words_that_say_so() {
    for part in [
        r#"<a xmlns:svg1="urn:s" xmlns:svg1="urn:s"/>"#,
        r#"<a xmlns:p="urn:one"><b xmlns:q="urn:q" xmlns:p="urn:two" xmlns:p="urn:two"/></a>"#,
        r#"<a xmlns="urn:a" xmlns="urn:a"></a>"#,
    ] {
        let words = why(run(part));
        assert!(words.contains("content.xml") && words.contains("declares one namespace prefix twice"), "{part}: {words}");
    }
    // A prefix declared again by an element inside another is a nested scope and no repeat.
    assert!(run(r#"<a xmlns:p="urn:one"><b xmlns:p="urn:one"><c xmlns:p="urn:two"/></b></a>"#).is_ok());
}

#[test]
fn a_tag_with_many_attributes_is_looked_at_once_and_a_repeat_at_its_end_is_found() {
    let names: String = (0..2_000).map(|i| format!(" n{i}=\"v\"")).collect();
    assert!(run(&format!("<a{names}/>")).is_ok());
    let words = why(run(&format!("<a{names} n0=\"w\"/>")));
    assert!(words.contains("names one attribute twice"), "{words}");
    let decls: String = (0..2_000).map(|i| format!(" xmlns:p{i}=\"urn:p\"")).collect();
    let words = why(run(&format!("<a{decls} xmlns:p1999=\"urn:p\"/>")));
    assert!(words.contains("declares one namespace prefix twice"), "{words}");
}

/// What the writers make that the container's defaults refuse: a manifest with the old document type declaration (an external id and no subset), and the document file's shapes
/// nested to the model's cap (407 elements); a part past the container's ceiling (512) is still refused, as a part that does not scan.
#[test]
fn a_manifest_with_a_document_type_declaration_and_a_part_nested_to_the_models_cap_are_looked_through() {
    let manifest = r#"<?xml version="1.0"?><!DOCTYPE manifest:manifest PUBLIC "-//OpenOffice.org//DTD Manifest 1.0//EN" "Manifest.dtd"><manifest:manifest xmlns:manifest="urn:m" manifest:version="1.2"><manifest:file-entry manifest:full-path="/"/></manifest:manifest>"#;
    assert!(run(manifest).is_ok());
    let repeated = manifest.replace(r#"<manifest:file-entry manifest:full-path="/"/>"#, r#"<manifest:file-entry a="1" a="2"/>"#);
    assert!(why(run(&repeated)).contains("names one attribute twice"));
    let nested = |n: usize| format!("{}{}", "<a>".repeat(n), "</a>".repeat(n));
    assert!(run(&nested(407)).is_ok());
    assert!(run(&nested(512)).is_ok());
    assert!(why(run(&nested(513))).contains("content.xml does not scan"));
    // Any other document type declaration is refused, as the container refuses it.
    assert!(why(run(r#"<!DOCTYPE a [<!ENTITY x "y">]><a/>"#)).contains("does not scan"));
}

#[test]
fn a_part_that_does_not_scan_is_refused_in_words_and_one_in_utf_16_is_left_to_the_writers_that_cannot_have_made_it() {
    assert!(why(run("<a><b></a>")).contains("content.xml does not scan"));
    let utf16: Vec<u8> = "<a x=\"1\" x=\"2\"/>".encode_utf16().flat_map(u16::to_le_bytes).collect();
    let bom: Vec<u8> = [0xFF, 0xFE].into_iter().chain(utf16).collect();
    assert!(check_part("meta.xml", &bom, &Limits::default(), &mut WriteWork::default()).is_ok());
}

#[test]
fn the_bytes_looked_at_are_counted_apart_from_the_scans_and_held_to_the_writers_cap() {
    let part = "<a x=\"1\"><b/></a>";
    let mut work = WriteWork::default();
    assert!(check_part("content.xml", part.as_bytes(), &Limits::default(), &mut work).is_ok());
    assert!(check_part("styles.xml", part.as_bytes(), &Limits::default(), &mut work).is_ok());
    assert_eq!(work.checked_name_bytes, 2 * part.len() as u64);
    assert_eq!(work.scan_bytes, 0, "the scans of the save are charged as they were");
    let tight = Limits { max_write_bytes: part.len() as u64, ..Limits::default() };
    let mut work = WriteWork::default();
    assert!(check_part("content.xml", part.as_bytes(), &tight, &mut work).is_ok(), "exactly the cap");
    assert!(matches!(check_part("styles.xml", part.as_bytes(), &tight, &mut work), Err(WriteError::Limit { .. })), "one byte past it");
}
