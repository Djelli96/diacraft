use super::*;

/// Every key of a command's params doc is its own entry, the five sheet keys are on each, and each command writes (it is journaled).
#[test]
fn the_params_docs_list_the_five_sheet_keys_and_each_command_its_own() {
    let own: [(&str, &[&str]); 4] = [
        ("sheet.add_row", &["section", "after", "before", "name", "type"]),
        ("sheet.delete_row", &["section", "row"]),
        ("sheet.add_section", &["section", "variant"]),
        ("sheet.delete_section", &["section"]),
    ];
    for spec in specs() {
        let keys = super::super::param_keys(spec.params).unwrap();
        assert_eq!(&keys[..5], ["id", "page", "master", "style", "document"], "{}", spec.id);
        let want = own.iter().find(|(id, _)| *id == spec.id).map(|(_, keys)| *keys).unwrap();
        assert_eq!(&keys[5..], want, "{}", spec.id);
        assert!(spec.journal, "{}: a row or a section is a change", spec.id);
    }
}

#[test]
fn a_row_is_a_name_or_a_whole_number_and_nothing_else() {
    let p = json!({"after": 3, "before": "Cost", "row": -1, "x": 1.5, "y": 4_294_967_296_u64, "z": null});
    assert_eq!(row_ref(&p, "after", "c").unwrap(), Some(RowRef::Number(3)));
    assert_eq!(row_ref(&p, "before", "c").unwrap(), Some(RowRef::Text("Cost".into())));
    assert_eq!(row_ref(&p, "z", "c").unwrap(), None);
    assert_eq!(row_ref(&p, "missing", "c").unwrap(), None);
    for key in ["row", "x", "y"] {
        assert!(row_ref(&p, key, "c").unwrap_err().to_string().contains("must be a row's name or a whole number"), "{key}");
    }
}
