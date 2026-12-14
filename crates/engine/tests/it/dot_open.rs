use diacraft_doc::{SectionKey, TextPart};
use diacraft_engine::Session;
use serde_json::json;

use crate::{native_common::Dir, run, snapshot};

fn open_graph(source: &str) -> Session {
    let dir = Dir::new();
    let file = dir.path("graph.gv");
    std::fs::write(&file, source).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path":file}));
    s
}

#[test]
fn an_implicit_label_keeps_the_literal_node_name() {
    let s = open_graph(r#"graph { "a\nb"; c [label="a\nb"] }"#);
    let page = s.document().unwrap().page(1).unwrap();
    let label = |index| match page.shapes.get(index).unwrap().text.as_ref().unwrap().parts.first() {
        Some(TextPart::Chars(text)) => text.to_string(),
        other => panic!("missing label: {other:?}"),
    };
    assert_eq!([label(0), label(1)], [r"a\nb", "a\nb"]);
}

#[test]
fn tiny_node_sizes_stay_positive_in_the_drawing() {
    let s = open_graph(r#"graph { a [pos="0,0",width="0.000000000001",height="0.000000000001"] }"#);
    let doc = s.document().unwrap();
    for cell in ["Width", "Height", "LocPinX", "LocPinY"] {
        assert!(crate::edit::num(doc, 1, cell) > 0.0, "{cell}");
    }
}

#[test]
fn parallel_edges_have_separate_paths_and_labels() {
    let s = open_graph(r#"digraph { a -> b [label=x]; a -> b [label=y]; a -> b [pos="0,0 1,1 2,2 3,3"] }"#);
    let doc = s.document().unwrap();
    let first = crate::edit::route(doc, 3);
    let second = crate::edit::route(doc, 4);
    assert_ne!(first, second);
    assert_eq!(first.first(), second.first());
    assert_eq!(first.last(), second.last());
    assert_ne!(crate::edit::num(doc, 3, "TxtPinY"), crate::edit::num(doc, 4, "TxtPinY"));
    assert!(crate::edit::geometry(doc, 5).iter().any(|row| row.0 == "NURBSTo"));
    assert_eq!(doc.page(1).unwrap().connects.len(), 6);
}

#[test]
fn a_self_loop_leaves_the_right_side_and_returns_from_above() {
    let s = open_graph("digraph { a -> a }");
    let route = crate::edit::route(s.document().unwrap(), 2);
    let first = route.first().unwrap();
    let last = route.last().unwrap();
    assert!(route[1].0 > first.0 && route[route.len() - 2].1 > last.1, "{route:?}");
    assert!(route.iter().all(|p| p.0 >= first.0 - 1e-6 || p.1 >= last.1 - 1e-6), "{route:?}");
}

#[test]
fn moving_nodes_keeps_automatic_loops_outside_and_parallel_edges_apart() {
    let mut s = open_graph("digraph { a -> b [label=x]; a -> b [label=y]; a -> a [label=loop] }");
    for (id, dy) in [(2, -0.5), (1, 0.25)] {
        run(&mut s, "shape.move", json!({"page": 1, "ids": [id], "dx": 0.0, "dy": dy}));
        let doc = s.document().unwrap();
        let straight = crate::edit::route(doc, 3);
        let offset = crate::edit::route(doc, 4);
        assert!(offset.iter().any(|point| (point.0 - straight[0].0).abs() > 0.1), "{offset:?}");
        let loopback = crate::edit::route(doc, 5);
        let start = loopback.first().unwrap();
        let end = loopback.last().unwrap();
        assert!(loopback.iter().any(|p| p.0 > start.0 + 0.1 && p.1 > end.1 + 0.1), "{loopback:?}");
        for connector in 3..=5 {
            let angle = |name| crate::edit::num(doc, connector, name);
            assert!((angle("Angle") + angle("TxtAngle")).abs() < 1e-6);
        }
    }
}

#[test]
fn dot_open_makes_editable_shapes_glue_and_cubic_geometry() {
    let dir = Dir::new();
    let file = dir.path("placed.gv");
    std::fs::write(
        &file,
        br#"digraph {
          graph [bb="0,0,180,120"]
          node [shape=ellipse,style=filled,fillcolor=blue]
          a [label="One",pos="36,36",width=1,height=0.5]
          b [label=<<B>Two</B>>,pos="144,108",width=1,height=0.5]
          a -> b [label="connects",dir=both,arrowtail=diamond,pos="s,60,46 e,124,99 64,50 80,70 104,90 120,95"]
        }"#,
    )
    .unwrap();
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path":file}));
    assert_eq!(opened["file"]["variant"], "dot");
    assert_eq!(opened["file"]["new_from_import"], true);
    assert!(s.path().is_none());
    assert!(!s.is_dirty());
    let doc = s.document().unwrap();
    assert_eq!(doc.title.as_ref(), "placed");
    let page = doc.page(1).unwrap();
    let label = |index| match page.shapes.get(index).unwrap().text.as_ref().unwrap().parts.first() {
        Some(TextPart::Chars(text)) => text.to_string(),
        other => panic!("missing label: {other:?}"),
    };
    assert_eq!([label(0), label(1), label(2)], ["One", "Two", "connects"]);
    assert_eq!(page.shapes.len(), 3);
    assert_eq!(page.connects.iter().map(|r| (r.from_sheet, r.to_sheet)).collect::<Vec<_>>(), [(3, 1), (3, 2)]);
    let connector = page.shapes.get(2).unwrap();
    assert_eq!(connector.sheet.cell("BeginArrow").unwrap().value.as_ref().unwrap().text(), "13");
    assert_eq!(connector.sheet.cell("EndArrow").unwrap().value.as_ref().unwrap().text(), "4");
    let geometry = connector.sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
    assert!(geometry.rows.iter().any(|row| row.row_type.as_deref() == Some("NURBSTo")));
}

#[test]
fn an_authored_dot_path_stays_visibly_glued_when_its_target_moves() {
    let dir = Dir::new();
    for marker in ["e,124,99 ", ""] {
        let file = dir.path("fixed.gv");
        let input = format!(
            r#"digraph {{
                a [pos="36,36",width=1,height=0.5]
                b [pos="144,108",width=1,height=0.5]
                a -> b [pos="s,60,46 {marker}64,50 80,70 104,90 120,95"]
            }}"#,
        );
        std::fs::write(&file, input).unwrap();
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path":file}));
        let prior = *crate::edit::route(s.document().unwrap(), 3).last().unwrap();

        run(&mut s, "shape.move", json!({"page": 1, "ids": [2], "dx": 0.75, "dy": 0.25}));
        let doc = s.document().unwrap();
        let last = *crate::edit::route(doc, 3).last().unwrap();
        let glued = (crate::edit::num(doc, 3, "EndX"), crate::edit::num(doc, 3, "EndY"));
        assert!((glued.0 - prior.0 - 0.75).abs() < 1e-6 && (glued.1 - prior.1 - 0.25).abs() < 1e-6, "glue moved with the target");
        assert!((last.0 - glued.0).abs() < 1e-6 && (last.1 - glued.1).abs() < 1e-6, "drawn end {last:?} is not glued at {glued:?}");
        assert!(crate::edit::geometry(doc, 3).iter().any(|row| row.0 == "NURBSTo"), "the authored curve remains");
    }
}

#[test]
fn invalid_dot_leaves_the_current_drawing_unchanged() {
    let dir = Dir::new();
    let file = dir.path("bad.dot");
    std::fs::write(&file, b"digraph { a -- b }").unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let before = snapshot(&s);
    let refusal = s.execute("file.open", &json!({"path":file})).unwrap_err();
    assert!(refusal.to_string().contains("edge operator"));
    let after = snapshot(&s);
    assert_eq!(after.document, before.document);
    assert_eq!(after.undo_steps, before.undo_steps);
}

#[test]
fn dot_open_lays_out_an_unplaced_undirected_graph_without_arrowheads() {
    let dir = Dir::new();
    let file = dir.path("unplaced.dot");
    std::fs::write(&file, b"graph { rankdir=LR; subgraph cluster_x { a; }; a -- b [arrowhead=normal]; }").unwrap();
    let mut s = Session::isolated();
    let result = run(&mut s, "file.open", json!({"path":file}));
    assert_eq!(result["file"]["warning_count"], 1, "{result}");
    let page = s.document().unwrap().page(1).unwrap();
    let pin = |index| page.shapes.get(index).unwrap().sheet.cell("PinX").unwrap().value.as_ref().unwrap().text().parse::<f64>().unwrap();
    assert!(pin(0) < pin(1));
    let connector = page.shapes.get(2).unwrap();
    assert_eq!(connector.sheet.cell("EndArrow").unwrap().value.as_ref().unwrap().text(), "0");
    assert_eq!(page.connects.len(), 2);
}

#[test]
fn a_dot_extension_does_not_hide_a_drawing_package() {
    let dir = Dir::new();
    let bytes = crate::native_common::vsdx_drawing();
    let file = dir.write("plan.GV", &bytes);
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path":file}));
    assert_eq!(opened["file"]["variant"], "vsdx");
    assert_eq!(s.document().unwrap().pages.len(), 2);
    assert!(diacraft_engine::dotfile::read_unattended(&bytes, "plan.dot").unwrap().is_none());
}

#[test]
fn a_dot_extension_does_not_limit_an_svg_to_four_mib() {
    let dir = Dir::new();
    let mut svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect width="8" height="8"/>"#.to_vec();
    svg.resize(5 << 20, b' ');
    svg.extend_from_slice(b"</svg>");
    let file = dir.write("picture.dot", &svg);
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path":file}));
    assert_eq!(opened["file"]["variant"], "svg");
}

#[test]
fn oversized_dot_is_refused_at_the_file_limit() {
    let dir = Dir::new();
    let file = dir.write("large.gv", b"digraph { a -> b }");
    std::fs::OpenOptions::new().write(true).open(&file).unwrap().set_len(diacraft_dot::MAX_INPUT as u64 + 1).unwrap();
    let mut s = Session::isolated();
    let err = s.execute("file.open", &json!({"path":file})).unwrap_err();
    assert!(err.to_string().contains(&format!("larger than {} bytes", diacraft_dot::MAX_INPUT)), "{err}");
}

#[test]
fn a_dot_extension_keeps_the_scene_reader_limit_even_with_a_late_type() {
    let dir = Dir::new();
    let mut scene = br#"{"elements":[],"#.to_vec();
    scene.resize(5 << 20, b' ');
    scene.extend_from_slice(br#""type":"excalidraw"}"#);
    let file = dir.write("scene.gv", &scene);
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path":file}));
    assert_eq!(opened["file"]["variant"], "excalidraw");
}
