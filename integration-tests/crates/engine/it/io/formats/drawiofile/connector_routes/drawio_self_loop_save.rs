//! A connector from a shape to itself that has no line is saved as a `.drawio` file that opens with no line (M-OUT-REREAD). Every page
//! is built in code.

use diacraft_doc::Document;
use diacraft_testkit::mxfile::{mxfile, plain_page};

use crate::io::formats::drawiofile::drawio_edge_glue::edge;
use crate::io::formats::drawiofile::drawio_open::route_of;
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, save};

/// The id of the connector of the page, and the places its route passes, in inches.
fn connector(doc: &Document) -> (u32, Vec<(f64, f64)>) {
    let shapes = &doc.first_foreground_page().expect("a page").shapes;
    let found = shapes.iter().find(|s| s.sheet.cells.contains_key("BeginX")).expect("a connector");
    (found.id, route_of(found))
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() <= 0.005 && (a.1 - b.1).abs() <= 0.005
}

#[test]
fn a_self_loop_with_no_line_has_none_after_a_save_and_a_second_open() {
    for style in [
        "edgeStyle=orthogonalEdgeStyle;orthogonalLoop=1;exitX=0.5;exitY=1;",
        "edgeStyle=none;orthogonalLoop=1;exitX=0;exitY=1;exitDx=0;exitDy=-15;exitPerimeter=0;",
        "edgeStyle=none;exitX=1;exitY=0.5;exitPerimeter=0;entryX=1;entryY=0.5;entryPerimeter=0;",
        "edgeStyle=orthogonalEdgeStyle;orthogonalLoop=1;exitX=0.3;exitY=0.2;exitPerimeter=0;entryX=0.3;entryY=0.2;entryPerimeter=0;",
    ] {
        let shape = "<mxCell id=\"a\" value=\"\" style=\"\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"200\" y=\"200\" width=\"100\" height=\"50\" as=\"geometry\"/></mxCell>";
        let cells = format!("{shape}{}", edge("e", style, "a", "a", ""));
        let opened = reopen(&mxfile(&[plain_page("Page-1", &cells)]));
        let (id, was) = connector(&opened);
        assert!(was.iter().all(|&p| near(p, was[0])), "{style}: it has no line: {was:?}");
        let (first, _) = save(&opened);
        let (again, _) = save(&reopen(&first));
        let id = format!("s{id}");
        for text in [first, again] {
            let (_, is) = connector(&reopen(&text));
            assert!(is.iter().all(|&p| near(p, was[0])), "{style}: {is:?} is not all at {:?}: {text}", was[0]);
            assert_eq!(key_of(&text, &id, "orthogonalLoop"), None, "{style}: {text}");
            for key in ["X", "Y", "Dx", "Dy", "Perimeter"] {
                let exit = key_of(&text, &id, &format!("exit{key}"));
                assert!(exit.is_some(), "{style}: exit{key}: {text}");
                assert_eq!(key_of(&text, &id, &format!("entry{key}")), exit, "{style}: entry{key}: {text}");
            }
        }
    }
}
