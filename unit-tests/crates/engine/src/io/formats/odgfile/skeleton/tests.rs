use super::*;

/// A drawing started from the built-in template `id`, as `file.new` makes it.
fn started_from(id: &str) -> Document {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({ "template": id })).unwrap();
    s.document().unwrap().clone()
}

fn holds_package_data(doc: &Document) -> bool {
    let own = Skeleton::of(doc);
    !(own.rels.is_empty()
        && own.content_types.is_empty()
        && own.props_rest.is_empty()
        && own.parts.is_empty()
        && own.rest.0.is_empty()
        && own.unknown.is_empty())
}

/// A model that holds no package data has nothing to leave out, and a built-in template's drawing holds exactly the skeleton's: the copy holds none of it and keeps the page, the
/// styles and the theme.
#[test]
fn a_built_in_templates_data_is_left_out_and_a_drawing_with_none_has_nothing_to_leave_out() {
    assert!(without_skeleton(&Document::new_blank()).is_none(), "a blank drawing holds none");
    for spec in template::templates() {
        let doc = started_from(spec.id);
        assert!(holds_package_data(&doc), "{}: a template's drawing holds the skeleton's data", spec.id);
        let bare = without_skeleton(&doc).unwrap_or_else(|| panic!("{}: the skeleton's data is left out", spec.id));
        assert!(!holds_package_data(&bare), "{}", spec.id);
        assert_eq!(crate::view::view_settings(&bare), crate::view::view_settings(&doc), "{}", spec.id);
        assert!(bare.parts.is_empty(), "{}", spec.id);
        assert_eq!(bare.pages.len(), doc.pages.len(), "{}", spec.id);
        assert_eq!(bare.styles.len(), doc.styles.len(), "{}", spec.id);
        assert_eq!(bare.themes.len(), doc.themes.len(), "{}", spec.id);
        assert!(bare.pages.iter().all(|p| p.rel_id.is_none() && p.part_name.is_none()), "{}: no page names a part of a package", spec.id);
        assert_eq!(bare.snap_words(), doc.snap_words(), "{}: the Snap & Glue words stay", spec.id);
    }
}

/// Anything of VSDX that is not exactly a built-in template's stays, whichever part of it: an extra row, an extra part, an extra element of the document's, or a row that is not the skeleton's.
#[test]
fn data_that_is_not_exactly_a_templates_is_not_left_out() {
    let doc = started_from("c4_diagram");
    let held = doc.vsdx.as_deref().cloned().unwrap();
    let mut extra_row = doc.clone();
    let mut more = held.clone();
    more.rels.push(
        held.rels
            .first()
            .cloned()
            .map(|mut r| {
                r.id = Arc::from("rId99");
                r
            })
            .unwrap(),
    );
    extra_row.vsdx = Some(Arc::new(more));
    assert!(without_skeleton(&extra_row).is_none(), "one row more");
    let mut extra_part = doc.clone();
    let mut parts: Vec<_> = doc.parts.iter().cloned().collect();
    parts.push(Arc::new(diacraft_doc::Part { name: Arc::from("/foo/bar.bin"), ..(**parts.first().unwrap()).clone() }));
    extra_part.parts = diacraft_doc::SharedVec::from_vec(parts);
    assert!(without_skeleton(&extra_part).is_none(), "one part more");
    let mut fewer = doc.clone();
    let mut less = held;
    less.rels.pop();
    fewer.vsdx = Some(Arc::new(less));
    assert!(without_skeleton(&fewer).is_none(), "one row fewer");
}
