//! The answer of `shape.drop`, held to the shape it made.

use serde_json::{Value, json};

use crate::Session;

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// The answer of `shape.drop` gives the size the shape has once the drop is done, in inches on paper. Catches a size taken from the master before the drop gave the shape its own, as a wall's
/// height at a drawing scale.
#[test]
fn a_drops_answer_gives_the_size_on_paper_that_its_shape_has() {
    let mut wrong = Vec::new();
    for scale in [1.0, 50.0] {
        for master in ["walls-shell-structure.wall", "road-shapes.road-square", "rectangle"] {
            let mut s = Session::new();
            run(&mut s, "file.new", json!({"units": "us"}));
            run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "in", "drawing": scale, "drawing_unit": "in"}));
            let answer = run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 5.0}));
            let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
            let frame = crate::draw::shape_frame(s.document().unwrap(), 1, id).unwrap();
            for (name, held) in [("width", frame.width), ("height", frame.height)] {
                let said = answer[name].as_f64().unwrap();
                if (said * scale - held).abs() > 1e-6 {
                    wrong.push(format!("{master} at 1:{scale}: the answer's {name} is {said} in on paper, and the shape's is {} in", held / scale));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The drop snaps the box of the shape it made. Catches a snap that takes the size the master has before the drop's own changes, as the Double tree square of Blocks, which is shorter in a
/// US drawing than its master.
#[test]
fn a_dropped_shape_snaps_by_the_box_it_has_once_it_is_dropped() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "us"}));
    run(&mut s, "snap.set", json!({"snap": true, "grid": false, "ruler": false, "snap_connection_points": false, "snap_geometry": true}));
    let id = |answer: &Value| u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let frame = |s: &Session, id: u32| crate::draw::shape_frame(s.document().unwrap(), 1, id).unwrap();
    let rectangle = id(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 5.0})));
    let rectangle = frame(&s, rectangle);
    let edge = rectangle.pin_x + rectangle.width / 2.0;
    // 0.75 in long, its left end aimed 0.02 in from the rectangle's right edge.
    let dropped = run(
        &mut s,
        "shape.drop",
        json!({"master": "connectors.double-tree-square", "stencil": "blocks", "page": 1, "x": edge + 0.395, "y": 5.0, "snap": true}),
    );
    let line = frame(&s, id(&dropped));
    let left = line.pin_x - line.width / 2.0;
    assert!((left - edge).abs() < 1e-6, "the left end is at {left}, and the edge it was aimed at is at {edge}");
}

/// A rack is as tall as its unit count makes it, which the drop of a group master reads before the shape has all it gets. Catches an answer and a ghost that keep the master's bare height, a
/// twelfth of the rack's at a drawing scale of 100.
#[test]
fn a_dropped_rack_answers_the_height_its_unit_count_gives_it() {
    let mut wrong = Vec::new();
    for master in ["rack-equipment.rack", "rack-equipment.cabinet"] {
        let mut s = Session::new();
        run(&mut s, "file.new", json!({"units": "us"}));
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "in", "drawing": 100.0, "drawing_unit": "in"}));
        let answer = run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 5.0}));
        let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
        let held = crate::draw::shape_frame(s.document().unwrap(), 1, id).unwrap().height;
        let said = answer["height"].as_f64().unwrap();
        if (said * 100.0 - held).abs() > 1e-6 {
            wrong.push(format!("{master}: the answer's height is {said} in on paper, and the shape's is {} in", held / 100.0));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A door let fall on a wall sits in it and takes its thickness, which the walls' step gives it after the drop itself. The answer and the window's ghost give the size of the door
/// as it is placed. Catches a size read before that step, as the height of the door's master.
#[test]
fn a_door_dropped_on_a_wall_answers_and_previews_the_thickness_it_has_in_the_wall() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
    let wall = run(&mut s, "shape.drop", json!({"master": "walls-doors-windows.wall", "page": 1, "x": 4.0, "y": 5.0}));
    run(&mut s, "sheet.set_cell", json!({"id": wall["id"], "page": 1, "cell": "Height", "formula": "300 mm"}));

    let door = crate::stencil::find_master("walls-doors-windows.door").unwrap();
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let ghost = crate::snap::drop_preview(doc, page, crate::snap::DropMaster::Stock(door), (4.0, 5.0)).unwrap();
    let answer = run(&mut s, "shape.drop", json!({"master": "walls-doors-windows.door", "page": 1, "x": 4.0, "y": 5.0}));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let held = crate::draw::shape_frame(s.document().unwrap(), 1, id).unwrap();

    // 300 mm of the drawing are 3 mm of paper.
    let thickness = 3.0 / 25.4;
    assert!((held.height / 100.0 - thickness).abs() < 1e-6, "the door is not in the wall: its height is {} in", held.height);
    let answered = (answer["width"].as_f64().unwrap(), answer["height"].as_f64().unwrap());
    let mut wrong = Vec::new();
    for (who, size) in [("the answer", answered), ("the ghost", (ghost.width(), ghost.height()))] {
        if (size.0 - held.width / 100.0).abs() > 1e-6 || (size.1 - thickness).abs() > 1e-6 {
            wrong.push(format!("{who} says {} by {} in on paper, and the door is {} by {thickness}", size.0, size.1, held.width / 100.0));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A window over no wall keeps the size its drop gives it, in the answer and in the ghost.
#[test]
fn a_window_dropped_on_no_wall_answers_and_previews_the_size_its_shape_has() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": "metric"}));
    run(&mut s, "shape.drop", json!({"master": "walls-doors-windows.wall", "page": 1, "x": 4.0, "y": 5.0}));
    let window = crate::stencil::find_master("walls-doors-windows.window").unwrap();
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let ghost = crate::snap::drop_preview(doc, page, crate::snap::DropMaster::Stock(window), (2.0, 2.0)).unwrap();
    let answer = run(&mut s, "shape.drop", json!({"master": "walls-doors-windows.window", "page": 1, "x": 2.0, "y": 2.0}));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let held = crate::draw::shape_frame(s.document().unwrap(), 1, id).unwrap();
    for size in [(answer["width"].as_f64().unwrap(), answer["height"].as_f64().unwrap()), (ghost.width(), ghost.height())] {
        assert!(
            (size.0 - held.width).abs() < 1e-6 && (size.1 - held.height).abs() < 1e-6,
            "{size:?}, and the window is {} by {}",
            held.width,
            held.height
        );
    }
}
