
/// The description of the `id` parameter of a command's params doc, if it has one.
fn id_doc(params: &str) -> Option<&str> {
    params.split(';').find_map(|entry| entry.trim().strip_prefix("id:")).map(str::trim)
}

/// The list of the commands whose `id` is no shape's is the registry's: every command whose `id` is said to be "the id of" a page or a stencil is in it, every other `id` is
/// a shape's (a shape, a connector, a line, a guide, a callout), and every name in it is a registered command that takes an `id`.
#[test]
fn the_commands_whose_id_names_no_shape_are_those_whose_doc_says_so() {
    let mut no_shape: Vec<&str> = Vec::new();
        let Some(doc) = id_doc(spec.params) else { continue };
        if doc.contains("the id of") {
            no_shape.push(spec.id);
        } else {
            assert!(
                ["shape", "connector", "line", "guide", "callout"].iter().any(|w| doc.contains(w)),
                "{}: an `id` that names neither a page nor a shape: {doc}",
                spec.id
            );
        }
    }
    no_shape.sort_unstable();
    let mut listed = ID_NAMES_NO_SHAPE.to_vec();
    listed.sort_unstable();
    assert_eq!(no_shape, listed);
}

/// The commands that read and write in one call are those whose doc says so: each of [`READ_UNLESS_GIVEN`] is a registered, journaled command that lists its keys and says "the
/// call only reads"; and a journaled command that says it and names shapes by `ids`, or by an `id` that is a shape's, is in the list, so that a command added later with a read
/// mode fails here, in a test, and not on a drawing with a locked layer.
#[test]
fn the_commands_that_read_and_write_in_one_are_those_whose_doc_says_the_call_only_reads() {
    for (id, keys) in READ_UNLESS_GIVEN {
        let spec = specs.iter().find(|spec| spec.id == *id).unwrap_or_else(|| panic!("{id} is not a registered command"));
        assert!(spec.journal, "{id}: a command that is no query");
        for key in *keys {
            assert!(listed.contains(key), "{id}: its params doc has no `{key}`");
        }
        assert!(spec.params.contains("the call only reads"), "{id}: its params doc does not say the call only reads");
    }
    for spec in specs.iter().filter(|spec| spec.journal && spec.params.contains("the call only reads")) {
        let names_shapes = listed.contains(&"ids") || (listed.contains(&"id") && !ID_NAMES_NO_SHAPE.contains(&spec.id));
        assert!(
            !names_shapes || READ_UNLESS_GIVEN.iter().any(|(id, _)| *id == spec.id),
            "{}: it reads and writes in one call and names shapes, so it belongs in READ_UNLESS_GIVEN",
            spec.id
        );
    }
}

/// A call gives nothing to write when each key is left out, `null` or `false`, and writes when one is any other value: a text (the empty one too) and `clear: true`.
#[test]
fn a_call_only_reads_when_it_gives_nothing_to_write() {
    let alt = specs.iter().find(|spec| spec.id == "shape.alt_text").unwrap();
    let reads = |p: Value| only_reads(alt, &p);
    assert!(reads(serde_json::json!({"id": 1})));
    assert!(reads(serde_json::json!({"id": 1, "clear": false, "title": null, "description": null})));
    assert!(!reads(serde_json::json!({"id": 1, "title": "x"})));
    assert!(!reads(serde_json::json!({"id": 1, "description": ""})), "the empty text clears");
    assert!(!reads(serde_json::json!({"id": 1, "clear": true})));
    assert!(!reads(serde_json::json!({"id": 1, "title": 5})), "a value that is no text is a write, which the command refuses in its own words");
    // A command that is not in the list is never a read.
    let delete = specs.iter().find(|spec| spec.id == "shape.delete").unwrap();
    assert!(!only_reads(delete, &serde_json::json!({"ids": [1]})));
}

/// Each command that passes over a shape on a locked layer is a registered, journaled command that names shapes by `ids`, and its params doc says it passes over them and
/// lists them in `skipped`, so that a program reading the doc knows the call is not refused for one.
#[test]
fn the_commands_that_pass_over_a_locked_shape_say_so_in_their_docs() {
    for id in PASSES_OVER_LOCKED {
        let spec = specs.iter().find(|spec| spec.id == *id).unwrap_or_else(|| panic!("{id} is not a registered command"));
        assert!(spec.journal, "{id}: a command that is no query");
        assert!(
            spec.params.contains("locked layer is passed over") && spec.params.contains("skipped"),
            "{id}: its params doc does not say it passes over them"
        );
        assert!(!READ_UNLESS_GIVEN.iter().any(|(read, _)| read == id), "{id}: a command is in one list or the other");
    }
}
