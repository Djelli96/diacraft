//! UML Use Case (tests first): the actor drawn as a stick figure with its name under it, the use case's ellipse, the subject that holds its use cases, the lines of the design's
//! section 6.1, the search words, the Quick Shapes and the template.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use serde_json::json;

use super::super::flowchart_tests::{blank, render, run};
use super::super::uml_class::tests::{cached, drop_in, near, odg_notes, text_of};

use crate::Session;
use crate::draw;

const STENCIL: &str = "uml-usecase";

const MASTER_IDS: [&str; 9] = [
    "uml-usecase.actor",
    "uml-usecase.use-case",
    "uml-usecase.subject",
    "uml-usecase.note",
    "uml-usecase.association",
    "uml-usecase.include",
    "uml-usecase.extend",
    "uml-usecase.generalization",
    "uml-usecase.note-link",
];

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    drop_in(s, STENCIL, master, x, y)
}

/// Whether the pixel at a place of the page (inches from its left and bottom edges) is clearly ink.
fn dark(r: &diacraft_render::Rendered, x: f64, y: f64) -> bool {
    let p = super::super::flowchart_tests::px(r, x, y);
    p[3] > 128 && u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 600
}

#[test]
fn a_note_is_the_same_dog_eared_box_as_the_class_stencils_and_holds_plain_text() {
    let mut s = blank();
    let note = drop_at(&mut s, "uml-usecase.note", 5.0, 4.25);
    assert_eq!(text_of(s.document().unwrap(), note), "Note");
    assert_eq!(draw::connection_points(s.document().unwrap(), 1, note).len(), 4);
    let drawn = render(&s);
    assert!(!dark(&drawn, 5.0 + 0.7 - 0.02, 4.25 + 0.4 - 0.02), "the cut corner is bare");
}

#[test]
fn an_actor_is_glued_to_a_use_case_by_an_association_and_the_end_follows_it() {
    let mut s = blank();
    let actor = drop_at(&mut s, "uml-usecase.actor", 2.0, 4.0);
    let use_case = drop_at(&mut s, "uml-usecase.use-case", 7.0, 4.0);
    let link = drop_at(&mut s, "uml-usecase.association", 4.5, 7.0);
    run(&mut s, "connector.reconnect", json!({ "page": 1, "id": link, "end": "begin", "target": { "id": actor } }));
    run(&mut s, "connector.reconnect", json!({ "page": 1, "id": link, "end": "end", "target": { "id": use_case } }));
    assert_eq!(s.document().unwrap().page(1).unwrap().connects.len(), 2);
    let before = cached(s.document().unwrap(), link, "EndY").unwrap();
    run(&mut s, "shape.move", json!({ "ids": [use_case], "dx": 0.0, "dy": -1.5 }));
    let after = cached(s.document().unwrap(), link, "EndY").unwrap();
    assert!(near(after, before - 1.5), "{before} to {after}");
}

#[test]
fn the_uml_use_case_template_is_listed_and_opens_its_stencil_beside_the_basic_shapes() {
    let mut s = Session::new();
    let templates = run(&mut s, "template.list", json!({}));
    let entry =
        templates["templates"].as_array().unwrap().iter().find(|t| t["id"] == "uml_use_case").unwrap_or_else(|| panic!("listed: {templates}"));
    assert!(entry["description"].as_str().unwrap().contains("UML 2.5.1"), "{entry}");
    run(&mut s, "file.new", json!({ "template": "uml_use_case" }));
    let list = run(&mut s, "stencil.list", json!({}));
    let open: Vec<&str> = list["stencils"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap()).collect();
    assert_eq!(open, ["uml-usecase"]);
}

#[test]
fn a_page_of_every_master_drops_and_draws_with_nothing_skipped() {
    let mut s = blank();
    for (n, id) in MASTER_IDS.iter().enumerate() {
        for k in 0..3 {
            drop_at(&mut s, id, 1.5 + 3.0 * f64::from(k), 0.8 + n as f64 * 0.8);
        }
    }
    let drawn = render(&s);
    assert!(drawn.skipped.is_empty(), "{:?}", drawn.skipped);
}

#[test]
fn no_master_of_the_stencil_is_written_as_a_rectangle_for_other_programs_in_an_odg() {
    for id in MASTER_IDS {
        let notes = odg_notes(STENCIL, id);
        assert!(notes.iter().all(|n| !n.contains("written as a rectangle")), "{id}: {notes:?}");
    }
}
