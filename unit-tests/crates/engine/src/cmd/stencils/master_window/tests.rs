use serde_json::json;

use super::*;

#[test]
fn a_call_that_changes_nothing_is_refused_in_words() {
    let words = Change::read(&json!({"master": 1}), "master.properties", true).err().map(|e| e.to_string()).unwrap();
    assert!(words.contains("at least one"), "{words}");
}

#[test]
fn every_property_is_read_and_a_wrong_one_is_refused() {
    let change = Change::read(
        &json!({"name": "Box", "prompt": "A box", "keywords": "crate", "icon_size": 4, "align_name": 3, "match_by_name": true}),
        "master.properties",
        true,
    )
    .unwrap();
    assert_eq!(
        (change.name.as_deref(), change.prompt.as_deref(), change.keywords.as_deref(), change.icon_size, change.align_name, change.match_by_name),
        (Some("Box"), Some("A box"), Some("crate"), Some(4), Some(3), Some(true))
    );
    for wrong in [
        json!({"icon_size": 5}),
        json!({"align_name": 4}),
        json!({"icon_size": -1}),
        json!({"prompt": "a\nb"}),
        json!({"prompt": "x".repeat(513)}),
        json!({"keywords": "x".repeat(1_001)}),
        json!({"name": ""}),
        json!({"match_by_name": "yes"}),
    ] {
        assert!(Change::read(&wrong, "master.properties", true).is_err(), "{wrong}");
    }
}

#[test]
fn every_icon_size_and_name_place_the_file_takes_is_taken() {
    for icon_size in 0..=4 {
        assert!(Change::read(&json!({"icon_size": icon_size}), "master.properties", true).is_ok(), "{icon_size}");
    }
    for align_name in 0..=3 {
        assert!(Change::read(&json!({"align_name": align_name}), "master.properties", true).is_ok(), "{align_name}");
    }
}

#[test]
fn a_number_outside_the_icon_sizes_and_name_places_is_refused_in_words() {
    let words = Change::read(&json!({"icon_size": 5}), "master.properties", true).err().map(|e| e.to_string()).unwrap();
    assert!(words.contains("from 0 to 4"), "{words}");
    let words = Change::read(&json!({"align_name": 4}), "master.properties", true).err().map(|e| e.to_string()).unwrap();
    assert!(words.contains("from 0 to 3"), "{words}");
}

#[test]
fn a_prompt_of_512_characters_passes() {
    assert!(Change::read(&json!({"prompt": "é".repeat(512)}), "master.properties", true).is_ok());
}

#[test]
fn the_properties_are_written_where_the_file_keeps_them() {
    let mut master = Master { id: 1, name: Some(Arc::from("Box")), name_u: Some(Arc::from("Box")), ..Master::default() };
    let change = Change::read(
        &json!({"prompt": "A box", "keywords": "crate carton", "icon_size": 1, "align_name": 0, "match_by_name": false}),
        "master.properties",
        true,
    )
    .unwrap();
    assert!(change.write(&mut master, &masters::Universal::Follow).unwrap());
    assert_eq!(master.raw.get("Prompt"), Some("A box"));
    assert_eq!((master.raw.get("IconSize"), master.raw.get("AlignName"), master.raw.get("MatchByName")), (Some("1"), Some("0"), Some("0")));
    assert_eq!(master.sheet.cell("ShapeKeywords").and_then(|c| c.value.as_ref()).map(CellValue::text), Some("crate carton"));
    assert!(!change.write(&mut master, &masters::Universal::Follow).unwrap(), "the same again changes nothing");
}

#[test]
fn a_rename_through_properties_keeps_the_universal_name_when_told() {
    let mut master = Master { id: 1, name: Some(Arc::from("Box")), name_u: Some(Arc::from("Box")), ..Master::default() };
    let change = Change::read(&json!({"name": "Crate"}), "master.properties", true).unwrap();
    assert!(change.write(&mut master, &masters::Universal::Keep).unwrap());
    assert_eq!((master.name.as_deref(), master.name_u.as_deref()), (Some("Crate"), Some("Box")));
}

#[test]
fn empty_search_words_leave_a_master_with_none_alone() {
    let mut master = Master::default();
    let change = Change::read(&json!({"keywords": ""}), "master.properties", true).unwrap();
    assert!(!change.write(&mut master, &masters::Universal::Follow).unwrap());
    assert!(master.sheet.cell("ShapeKeywords").is_none());
}
