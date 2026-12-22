//! What a shape keeps of its element for a save back to a scene, and what the reader takes of a link and of a text where none belongs.
use crate::support::encoded;
use diacraft_doc::Shape;
use diacraft_scenejson::{KEPT_ID, KEPT_SEED, Limits, read};
use serde_json::{Value, json};

/// The `User` rows of a shape, by name, as their values' texts.
fn kept(shape: &Shape) -> Vec<(String, String)> {
    let user = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "User").flat_map(|s| s.rows.iter());
    user.filter_map(|row| Some((row.name.as_deref()?.to_owned(), row.cells.get("Value")?.value.as_ref()?.text().to_owned())))
        .filter(|(name, _)| name.starts_with("excalidraw"))
        .collect()
}
fn shapes(elements: &[Value]) -> Vec<Shape> {
    let read = read(&encoded(elements), &Limits::default()).unwrap();
    read.doc.pages.get(0).unwrap().shapes.iter().map(|s| (**s).clone()).collect()
}
fn rows(id: &str, seed: &str) -> Vec<(String, String)> {
    vec![(KEPT_ID.to_owned(), id.to_owned()), (KEPT_SEED.to_owned(), seed.to_owned())]
}

#[test]
fn a_shape_keeps_the_id_and_the_seed_and_nothing_else() {
    let element = json!({"id":"A","type":"rectangle","x":0,"y":0,"width":100,"height":50,"seed":7,"version":4,"created":1_700_000_000_000_i64,"roughness":2,"fillStyle":"hachure"});
    assert_eq!(kept(&shapes(&[element])[0]), rows("A", "7"));
}

#[test]
fn every_kind_of_element_keeps_its_own() {
    let box_of =
        |id: &str, kind: &str| json!({"id":id,"type":kind,"x":0,"y":0,"width":100,"height":50,"seed":3,"text":"t","points":[[0,0],[40,10],[80,0]]});
    for kind in ["rectangle", "ellipse", "diamond", "text", "line", "arrow", "freedraw", "image", "stickynote", "iframe"] {
        assert_eq!(kept(&shapes(&[box_of("one", kind)])[0]), rows("one", "3"), "{kind}");
    }
    // A label keeps its own beside its owner's.
    let owner = json!({"id":"o","type":"rectangle","x":0,"y":0,"width":100,"height":50,"seed":1,"boundElements":[{"id":"t","type":"text"}]});
    let label = json!({"id":"t","type":"text","x":10,"y":10,"width":20,"height":25,"seed":2,"text":"Hi","containerId":"o"});
    let both = shapes(&[owner, label]);
    assert_eq!((kept(&both[0]), kept(&both[1])), (rows("o", "1"), rows("t", "2")));
}

#[test]
fn an_id_the_reader_made_up_and_a_seed_that_is_no_whole_number_are_not_kept() {
    let of = |id: Value, seed: Value| json!({"id":id,"type":"rectangle","x":0,"y":0,"width":10,"height":10,"seed":seed});
    let made = shapes(&[of(json!("r"), json!(1.5)), of(json!("r"), json!("7")), of(json!(null), json!(null)), of(json!("q"), json!(-4))]);
    let id = |id: &str| vec![(KEPT_ID.to_owned(), id.to_owned())];
    assert_eq!(made.iter().map(kept).collect::<Vec<_>>(), [id("r"), vec![], vec![], rows("q", "-4")]);
}

/// A scheme is a scheme with its colon: the word alone is a path on the editor's own site, which no drawing can follow.
#[test]
fn a_link_with_no_colon_after_its_scheme_is_dropped() {
    let of = |link: &str| json!({"id":"r","type":"rectangle","x":0,"y":0,"width":10,"height":10,"link":link});
    let links = |link: &str| {
        let read = read(&encoded(&[of(link)]), &Limits::default()).unwrap();
        let page = read.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.sections.iter().filter(|s| s.name.as_str() == "Hyperlink").count();
        (page, read.report.notes.get("scenejson_link_dropped").map_or(0, |n| n.count))
    };
    for kept in ["https://example.org", "HTTP://example.org", "mailto:a@example.org"] {
        assert_eq!(links(kept), (1, 0), "{kept}");
    }
    for dropped in ["https", "http", "mailto", "", "javascript:alert(1)", "https\u{7}://example.org"] {
        assert_eq!(links(dropped), (0, 1), "{dropped:?}");
    }
}

/// A text where an object or a number belongs is held until the scene is built, so it counts in the memory of the read.
#[test]
fn a_long_text_in_a_field_that_takes_none_is_charged() {
    let peak = |field: &str, text: &str| {
        let mut element = json!({"id":"r","type":"rectangle","x":0,"y":0,"width":10,"height":10});
        element[field] = json!(text);
        read(&encoded(&[element]), &Limits::default()).unwrap().report.work.peak_live_bytes
    };
    for field in ["roundness", "crop", "seed"] {
        let (short, long) = (peak(field, "x"), peak(field, &"x".repeat(100_000)));
        // The file's bytes are charged three times over as it is read. The text that is held is on top of that.
        assert!(long - short >= 99_999 * 4, "{field}: {short} {long}");
    }
}
