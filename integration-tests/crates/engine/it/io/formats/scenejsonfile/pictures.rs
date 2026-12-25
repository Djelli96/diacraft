//! A scene opens as shapes, even when an ordinary picture name hides it.
use crate::{run, support::native_common::Dir};
use diacraft_engine::{Session, memory::Budget, scenejsonfile};
use diacraft_scenejson::write::carrier;
use diacraft_testkit::{
    scenejson::{encoded, rect},
    scenejson_media::png,
};
use serde_json::json;

const SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12"><rect width="12" height="12"/></svg>"#;

fn pictures(input: &[u8]) -> [(&'static str, Vec<u8>); 2] {
    [("plain.png", carrier::png(&png(), input).unwrap()), ("plain.svg", carrier::svg(SVG, input).unwrap())]
}

#[test]
fn opens_the_editable_scene_with_or_without_a_window() {
    let dir = Dir::new();
    let budget = Budget::private();
    let _entered = budget.enter();
    let scene = encoded(&[rect("a", 0., 0., 96., 48.), rect("b", 120., 0., 60., 60.)]);
    for (name, bytes) in pictures(&scene) {
        let path = dir.write(name, &bytes);
        assert_eq!(diacraft_engine::drop_kind(std::path::Path::new(&path)).unwrap(), diacraft_engine::DropKind::Open);
        let mut s = Session::with_budget(budget.clone());
        let answer = run(&mut s, "file.open", json!({"path":path}));
        assert_eq!(answer["file"]["variant"], "excalidraw");
        assert_eq!(answer["file"]["form"], name.split_once('.').unwrap().1);
        assert_eq!(answer["file"]["bytes"], bytes.len());
        assert!(s.source().is_none());
        assert!(!s.is_dirty());
        let page = s.document().unwrap().first_foreground_page().unwrap();
        assert_eq!(page.shapes.len(), 2);
        assert!(page.shapes.iter().all(|shape| shape.foreign.is_none()));
        let (doc, _) = scenejsonfile::read_unattended(&bytes, name).unwrap().unwrap();
        assert_eq!(doc.first_foreground_page().unwrap().shapes.len(), 2);
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }
}

#[test]
fn damaged_scene_opens_only_the_picture_and_says_so() {
    let dir = Dir::new();
    let budget = Budget::private();
    let _entered = budget.enter();
    for (name, bytes) in pictures(br#"{"type":"excalidraw","elements":5}"#) {
        let mut s = Session::with_budget(budget.clone());
        let result = run(&mut s, "file.open", json!({"path":dir.write(name, &bytes)}));
        assert!(result["file"]["warnings"].to_string().contains("embedded scene"), "{result}");
        let page = s.document().unwrap().first_foreground_page().unwrap();
        assert_eq!(page.shapes.len(), 1);
        assert!(page.shapes.iter().next().unwrap().foreign.is_some());
        let (doc, notes) = scenejsonfile::read_unattended(&bytes, name).unwrap().unwrap();
        assert_eq!(notes.notes[0].class, "scenejson_picture_only");
        assert!(doc.first_foreground_page().unwrap().shapes.iter().next().unwrap().foreign.is_some());
    }
    for plain in [png(), SVG.to_vec()] {
        assert!(scenejsonfile::read_unattended(&plain, "picture").unwrap().is_none());
    }
}
