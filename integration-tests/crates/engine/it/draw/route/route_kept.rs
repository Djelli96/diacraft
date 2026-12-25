//! An edit gives the same routes in a session kept open as in one that opens the saved drawing, and with line jumps on as with them off.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_jumps::Dice;
use crate::draw::shapes::edit::id_of;
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, run};

/// Rectangles above, below and beside one another with connectors that cross, so that a rectangle moved lands on a line or leaves one it was in the way of.
/// → the session, the rectangles and the connectors.
fn drawing() -> (Session, Vec<u32>, Vec<u32>) {
    let mut s = blank_session();
    let boxes: Vec<u32> = [[1.0, 5.0], [7.0, 5.0], [4.0, 8.0], [4.0, 1.0], [4.0, 5.0]]
        .into_iter()
        .map(|[x, y]| id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, y], [x + 0.8, y + 0.6]]}))))
        .collect();
    let wires = [(0, 1), (2, 3), (0, 2), (3, 1)]
        .into_iter()
        .map(|(a, b)| id_of(&run(&mut s, "connector.add", json!({"from": {"id": boxes[a]}, "to": {"id": boxes[b]}}))))
        .collect();
    (s, boxes, wires)
}

/// One edit of the rectangles `boxes`: a move, or now and then a delete (the drawing keeps two rectangles).
fn edit(dice: &mut Dice, boxes: &mut Vec<u32>) -> (&'static str, Value) {
    let at = usize::try_from(dice.roll(u32::try_from(boxes.len()).unwrap())).unwrap();
    let id = boxes[at];
    if dice.roll(6) == 0 && boxes.len() > 2 {
        boxes.remove(at);
        return ("shape.delete", json!({"ids": [id], "connectors": false}));
    }
    ("shape.move", json!({"ids": [id], "dx": f64::from(dice.roll(13)) * 0.5 - 3.0, "dy": f64::from(dice.roll(13)) * 0.5 - 3.0}))
}

/// Holds the routes of `wires` in `a` and `b` to the same points, to a millionth of an inch.
fn assert_same_routes(a: &mut Session, b: &mut Session, wires: &[u32], what: &str) {
    for &wire in wires {
        let points =
            |s: &mut Session| -> Vec<[f64; 2]> { serde_json::from_value(run(s, "connector.path", json!({"id": wire}))["points"].clone()).unwrap() };
        let (first, second) = (points(a), points(b));
        let same =
            first.len() == second.len() && first.iter().zip(&second).all(|(p, q)| (p[0] - q[0]).abs() < 1.0e-6 && (p[1] - q[1]).abs() < 1.0e-6);
        assert!(same, "{what}: connector {wire} runs {first:?} in one and {second:?} in the other");
    }
}

#[test]
fn an_edit_in_a_session_kept_open_is_the_edit_of_the_saved_drawing_opened_anew() {
    for seed in [3, 11, 29] {
        let dir = Dir::new();
        let (mut kept, mut boxes, wires) = drawing();
        let mut dice = Dice(seed);
        for step in 0..10 {
            let file = dir.path(&format!("{step}.diacraft"));
            run(&mut kept, "file.save_as", json!({"path": file}));
            let mut anew = Session::isolated();
            run(&mut anew, "file.open", json!({"path": file}));
            let (command, params) = edit(&mut dice, &mut boxes);
            run(&mut kept, command, params.clone());
            run(&mut anew, command, params.clone());
            assert_same_routes(&mut kept, &mut anew, &wires, &format!("seed {seed}, step {step}, {command} {params}"));
        }
    }
}

#[test]
fn line_jumps_change_no_route_whatever_is_moved_or_deleted() {
    for seed in [3, 11, 29] {
        let ((mut with, mut boxes, wires), (mut without, ..)) = (drawing(), drawing());
        run(&mut without, "connector.line_jumps", json!({"code": 0}));
        let mut dice = Dice(seed);
        for step in 0..10 {
            let (command, params) = edit(&mut dice, &mut boxes);
            run(&mut with, command, params.clone());
            run(&mut without, command, params.clone());
            assert_same_routes(&mut with, &mut without, &wires, &format!("seed {seed}, step {step}, {command} {params}"));
        }
    }
}
