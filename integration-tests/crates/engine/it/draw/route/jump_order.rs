//! A change of the drawing order moves the line jumps at once, on a page whose `LineJumpCode` goes by the order (4, the last displayed line jumps; 5, the first).
//!
//! The page here: a level connector H from (2, 5) to (6, 5), then an upright connector V from (4, 3) to (4, 7), both with free ends, so that V is above H.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, geometry, id_of};
use crate::{Snapshot, blank_session, run, snapshot};

fn line(s: &mut Session, from: (f64, f64), to: (f64, f64)) -> u32 {
    id_of(&run(s, "connector.add", json!({"from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}})))
}

fn crossing() -> (Session, u32, u32) {
    let mut s = blank_session();
    let h = line(&mut s, (2.0, 5.0), (6.0, 5.0));
    let v = line(&mut s, (4.0, 3.0), (4.0, 7.0));
    (s, h, v)
}

fn code(s: &mut Session, code: u32) {
    run(s, "connector.line_jumps", json!({"code": code}));
}

fn order(s: &mut Session, id: u32, to: &str) {
    run(s, "shape.order", json!({"ids": [id], "to": to}));
}

fn rows(s: &Session, id: u32) -> Vec<(String, f64, f64)> {
    geometry(doc(s), id)
}

/// Whether the route of connector `id` carries a jump.
fn jumps(s: &Session, id: u32) -> bool {
    rows(s, id).iter().any(|row| row.0 == "ArcTo")
}

/// (H jumps, V jumps).
fn who(s: &Session, h: u32, v: u32) -> (bool, bool) {
    (jumps(s, h), jumps(s, v))
}

#[test]
fn a_change_of_the_drawing_order_moves_the_line_jump_at_once_where_the_code_goes_by_the_order() {
    let (mut s, h, v) = crossing();
    code(&mut s, 4);
    assert_eq!(who(&s, h, v), (false, true), "code 4, H below V");
    order(&mut s, v, "back");
    assert_eq!(who(&s, h, v), (true, false), "code 4, V sent to the back");

    let (mut s, h, v) = crossing();
    code(&mut s, 4);
    order(&mut s, h, "front");
    assert_eq!(who(&s, h, v), (true, false), "code 4, H brought to the front");

    let (mut s, h, v) = crossing();
    code(&mut s, 5);
    assert_eq!(who(&s, h, v), (true, false), "code 5, H below V");
    order(&mut s, v, "back");
    assert_eq!(who(&s, h, v), (false, true), "code 5, V sent to the back");
}

#[test]
fn bring_forward_and_send_backward_move_the_line_jump_too() {
    let (mut s, h, v) = crossing();
    code(&mut s, 4);
    order(&mut s, v, "backward");
    assert_eq!(who(&s, h, v), (true, false), "V one step back");
    order(&mut s, v, "forward");
    assert_eq!(who(&s, h, v), (false, true), "V one step forward");
}

#[test]
fn a_change_of_order_changes_no_route_where_the_code_does_not_go_by_the_order() {
    for value in [1, 2, 3] {
        let (mut s, h, v) = crossing();
        code(&mut s, value);
        let before = (rows(&s, h), rows(&s, v));
        order(&mut s, v, "back");
        order(&mut s, h, "front");
        assert_eq!((rows(&s, h), rows(&s, v)), before, "code {value}");
    }
}

/// K is above H, crosses it and holds no jump, as a file may save a connector: the code was written on the page's sheet, which makes no jumps.
#[test]
fn a_connector_whose_order_against_those_it_crosses_stays_keeps_its_rows() {
    let mut s = blank_session();
    code(&mut s, 0);
    let h = line(&mut s, (2.0, 5.0), (6.0, 5.0));
    let k = line(&mut s, (3.0, 3.0), (3.0, 7.0));
    let v = line(&mut s, (4.0, 3.0), (4.0, 7.0));
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "LineJumpCode", "formula": "4"}));
    assert_eq!((jumps(&s, h), jumps(&s, k), jumps(&s, v)), (false, false, false), "writing the cell makes no jumps");
    let plain = rows(&s, k);
    order(&mut s, v, "back");
    assert!(jumps(&s, h), "H is above V now and jumps over it");
    assert_eq!(rows(&s, k), plain, "K is above H as it was");
}

#[test]
fn a_path_set_by_hand_keeps_its_corners_when_its_jump_moves() {
    let (mut s, h, v) = crossing();
    code(&mut s, 4);
    run(&mut s, "connector.edit_path", json!({"id": h, "leg": 0, "to": 5.5}));
    let path = |s: &mut Session| -> (Value, Value) {
        let said = run(s, "connector.path", json!({"id": h}));
        (said["points"].clone(), said["hand_edited"].clone())
    };
    let before = path(&mut s);
    assert_eq!(before.1, json!(true));
    assert_eq!(who(&s, h, v), (false, true));
    order(&mut s, v, "back");
    assert_eq!(who(&s, h, v), (true, false));
    assert_eq!(path(&mut s), before);
}

#[test]
fn a_change_of_order_and_its_line_jumps_are_one_undo_step() {
    let (mut s, h, v) = crossing();
    code(&mut s, 4);
    let held = (rows(&s, h), rows(&s, v));
    let steps = snapshot(&s).undo_steps;
    order(&mut s, v, "back");
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    let moved = (rows(&s, h), rows(&s, v));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((rows(&s, h), rows(&s, v)), held);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!((rows(&s, h), rows(&s, v)), moved);
    assert_eq!(who(&s, h, v), (true, false));
}

#[test]
fn an_order_that_does_not_change_is_no_undo_step() {
    let (mut s, _, v) = crossing();
    code(&mut s, 4);
    let held = snapshot(&s);
    order(&mut s, v, "front");
    // The journal records the command; nothing else moves, the undo steps among them.
    assert_eq!(Snapshot { journal: held.journal.clone(), ..snapshot(&s) }, held);
}
