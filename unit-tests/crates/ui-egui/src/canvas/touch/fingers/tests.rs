//! The gestures the fingers make, played on the machine alone.

use std::time::Duration;

use egui::{Pos2, pos2};

use super::{Fingers, Gesture, Under};

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn at(x: f32, y: f32) -> Pos2 {
    pos2(x, y)
}

#[test]
fn a_finger_lifted_within_half_a_second_without_leaving_its_place_taps() {
    let (mut f, mut out) = (Fingers::default(), Vec::new());
    f.start(1, at(10.0, 10.0), ms(0), Under::Nothing, &mut out);
    f.moved(1, at(17.0, 17.0), &mut out);
    f.ended(1, at(17.0, 17.0), ms(500), &mut out);
    assert_eq!(out, [Gesture::Tap { at: at(10.0, 10.0) }]);
    assert!(!f.any());
}

#[test]
fn a_finger_that_stays_longer_holds() {
    let (mut f, mut out) = (Fingers::default(), Vec::new());
    f.start(1, at(10.0, 10.0), ms(0), Under::Shape, &mut out);
    f.ended(1, at(10.0, 10.0), ms(501), &mut out);
    assert_eq!(out, [Gesture::Hold { at: at(10.0, 10.0) }]);
}

#[test]
fn a_finger_past_the_slop_drags_from_where_it_came_down() {
    let (mut f, mut out) = (Fingers::default(), Vec::new());
    f.start(1, at(100.0, 100.0), ms(0), Under::Nothing, &mut out);
    f.moved(1, at(105.0, 100.0), &mut out);
    assert!(out.is_empty(), "ten points are not yet a drag: {out:?}");
    f.moved(1, at(111.0, 100.0), &mut out);
    f.moved(1, at(160.0, 130.0), &mut out);
    f.ended(1, at(160.0, 130.0), ms(100), &mut out);
    assert_eq!(
        out,
        [
            Gesture::DragStart { start: at(100.0, 100.0), at: at(111.0, 100.0) },
            Gesture::DragMove { at: at(160.0, 130.0) },
            Gesture::DragEnd { at: at(160.0, 130.0) },
        ]
    );
}

#[test]
fn a_second_finger_calls_a_drag_off_and_pinches() {
    let (mut f, mut out) = (Fingers::default(), Vec::new());
    f.start(1, at(200.0, 300.0), ms(0), Under::Shape, &mut out);
    f.moved(1, at(220.0, 300.0), &mut out);
    out.clear();
    f.start(2, at(400.0, 300.0), ms(10), Under::Nothing, &mut out);
    f.moved(2, at(440.0, 300.0), &mut out);
    assert_eq!(out, [Gesture::DragOff, Gesture::Pinch { from: at(310.0, 300.0), to: at(330.0, 300.0), factor: 220.0 / 180.0 }]);
    out.clear();
    f.ended(2, at(440.0, 300.0), ms(50), &mut out);
    f.moved(1, at(500.0, 300.0), &mut out);
    f.ended(1, at(500.0, 300.0), ms(60), &mut out);
    assert!(out.is_empty(), "the finger left does nothing: {out:?}");
    assert!(!f.any());
}

#[test]
fn a_finger_that_taps_while_another_rests_on_a_shape_is_a_held_tap() {
    let (mut f, mut out) = (Fingers::default(), Vec::new());
    f.start(1, at(100.0, 100.0), ms(0), Under::Shape, &mut out);
    for n in 2..5 {
        f.start(n, at(300.0, 100.0), ms(600), Under::Nothing, &mut out);
        f.ended(n, at(302.0, 100.0), ms(700), &mut out);
        f.use_resting();
    }
    assert_eq!(out.len(), 3);
    assert!(out.iter().all(|g| *g == Gesture::HeldTap { held: at(100.0, 100.0), at: at(300.0, 100.0) }), "{out:?}");
    out.clear();
    f.ended(1, at(100.0, 100.0), ms(800), &mut out);
    assert!(out.is_empty(), "lifting the resting finger adds nothing: {out:?}");
}

#[test]
fn two_fingers_that_move_on_shapes_pinch() {
    let (mut f, mut out) = (Fingers::default(), Vec::new());
    f.start(1, at(200.0, 300.0), ms(0), Under::Shape, &mut out);
    f.start(2, at(400.0, 300.0), ms(5), Under::Shape, &mut out);
    f.moved(1, at(150.0, 300.0), &mut out);
    f.moved(2, at(450.0, 300.0), &mut out);
    let factor: f32 = out.iter().map(|g| if let Gesture::Pinch { factor, .. } = g { *factor } else { 1.0 }).product();
    assert!((factor - 1.5).abs() < 1e-4, "{out:?}");
}

#[test]
fn a_third_finger_is_ignored() {
    let (mut f, mut out) = (Fingers::default(), Vec::new());
    f.start(1, at(100.0, 100.0), ms(0), Under::Nothing, &mut out);
    f.start(2, at(200.0, 100.0), ms(0), Under::Nothing, &mut out);
    f.start(3, at(300.0, 100.0), ms(0), Under::Nothing, &mut out);
    f.moved(3, at(400.0, 100.0), &mut out);
    f.ended(3, at(400.0, 100.0), ms(10), &mut out);
    assert!(out.is_empty(), "{out:?}");
}

#[test]
fn a_lost_touch_calls_a_drag_off_and_a_finger_started_again_begins_afresh() {
    let (mut f, mut out) = (Fingers::default(), Vec::new());
    f.start(1, at(100.0, 100.0), ms(0), Under::Nothing, &mut out);
    f.moved(1, at(150.0, 100.0), &mut out);
    out.clear();
    f.lost(1, &mut out);
    assert_eq!(out, [Gesture::DragOff]);
    assert!(!f.any());
    out.clear();
    f.start(1, at(10.0, 10.0), ms(20), Under::Nothing, &mut out);
    f.start(1, at(20.0, 10.0), ms(30), Under::Nothing, &mut out);
    f.ended(1, at(20.0, 10.0), ms(40), &mut out);
    assert_eq!(out, [Gesture::Tap { at: at(20.0, 10.0) }]);
}
