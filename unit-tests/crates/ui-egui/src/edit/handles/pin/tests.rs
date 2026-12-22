//! The pin's rules that need no window: when it shows, which of the nine places a point is, and which place of a box is near.

use std::time::Duration;

use diacraft_engine::draw::Place;

use super::{Drag, FRACTIONS, LINGER, PinState, Touch, Zone, inside_box, nearest_place, place_of, places_of};
use crate::edit::geom::Basis;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn none() -> Touch {
    Touch::default()
}

/// The pin in the state a shown pin is left in by the pointer on the rotation handle at time 0.
fn shown() -> PinState {
    let mut pin = PinState::default();
    pin.step(ms(0), Zone::Handle, Drag::None, none());
    assert!(pin.shown, "the pointer on the handle shows it");
    pin
}

#[test]
fn only_the_handle_shows_the_pin() {
    let mut pin = PinState::default();
    for zone in [Zone::Away, Zone::Inside, Zone::Pin] {
        assert_eq!(pin.step(ms(0), zone, Drag::None, none()), None);
        assert!(!pin.shown, "{zone:?} alone shows nothing");
    }
    pin.step(ms(0), Zone::Handle, Drag::None, none());
    assert!(pin.shown);
}

#[test]
fn it_stays_while_the_pointer_is_on_the_handle_the_pin_or_the_box() {
    for zone in [Zone::Handle, Zone::Pin, Zone::Inside] {
        let mut pin = shown();
        assert_eq!(pin.step(ms(10_000), zone, Drag::None, none()), None);
        assert!(pin.shown, "{zone:?}");
    }
}

#[test]
fn it_goes_half_a_second_after_the_pointer_left_everything() {
    let mut pin = shown();
    assert_eq!(pin.step(ms(1_000), Zone::Away, Drag::None, none()), Some(LINGER), "the wait starts when the pointer leaves");
    assert!(pin.shown);
    assert_eq!(pin.step(ms(1_400), Zone::Away, Drag::None, none()), Some(ms(100)), "what is left of it");
    assert!(pin.shown, "400 ms: still there");
    assert_eq!(pin.step(ms(1_500), Zone::Away, Drag::None, none()), None, "500 ms: gone");
    assert!(!pin.shown);
}

#[test]
fn coming_back_to_the_box_stops_the_wait() {
    let mut pin = shown();
    pin.step(ms(1_000), Zone::Away, Drag::None, none());
    pin.step(ms(1_300), Zone::Inside, Drag::None, none());
    assert_eq!(pin.left, None, "the wait is over");
    pin.step(ms(1_400), Zone::Away, Drag::None, none());
    assert_eq!(pin.step(ms(1_800), Zone::Away, Drag::None, none()), Some(ms(100)), "and a new one begins where the pointer left again");
    assert!(pin.shown);
}

#[test]
fn a_drag_of_the_handle_or_the_pin_keeps_it_and_another_drag_takes_it_away() {
    let mut pin = shown();
    pin.step(ms(1_000), Zone::Away, Drag::Pin, none());
    assert!(pin.shown, "the pointer far off, the handle being dragged");
    assert_eq!(pin.left, None);
    pin.step(ms(1_001), Zone::Inside, Drag::Other, none());
    assert!(!pin.shown, "a move of the shape takes it away");
}

#[test]
fn a_finger_on_the_handle_holds_it_until_the_next_tap_elsewhere() {
    let mut pin = PinState::default();
    pin.step(ms(0), Zone::Handle, Drag::None, Touch { pressed: true, finger: true });
    assert!(pin.held && pin.shown);
    assert_eq!(pin.step(ms(60_000), Zone::Away, Drag::None, none()), None, "it does not wait to go");
    assert!(pin.shown);
    pin.step(ms(60_001), Zone::Away, Drag::None, Touch { pressed: true, finger: true });
    assert!(!pin.held, "a tap elsewhere lets it go");
    pin.step(ms(60_002), Zone::Away, Drag::None, none());
    assert_eq!(pin.step(ms(60_502), Zone::Away, Drag::None, none()), None);
    assert!(!pin.shown, "after its half second");
}

#[test]
fn a_click_of_a_mouse_on_the_handle_holds_nothing() {
    let mut pin = PinState::default();
    pin.step(ms(0), Zone::Handle, Drag::None, Touch { pressed: true, finger: false });
    assert!(!pin.held);
}

#[test]
fn a_tap_on_the_pin_keeps_what_was_held() {
    let mut pin = PinState::default();
    pin.step(ms(0), Zone::Handle, Drag::None, Touch { pressed: true, finger: true });
    pin.step(ms(1), Zone::Pin, Drag::None, Touch { pressed: true, finger: true });
    assert!(pin.held, "the pin is part of the pin's own showing");
}

#[test]
fn hide_and_reset_differ_in_what_they_keep() {
    let mut pin = shown();
    pin.set_at = Some((1.0, 2.0));
    pin.hide();
    assert!(!pin.shown);
    assert_eq!(pin.set_at, Some((1.0, 2.0)), "Escape takes the mark away and leaves where the turns are about");
    pin.reset();
    assert_eq!(pin.set_at, None, "a new selection puts it back in the middle");
}

#[test]
fn the_nine_places_come_in_the_engines_order() {
    let names: Vec<&str> = Place::ALL.iter().map(|p| p.name()).collect();
    assert_eq!(
        names,
        ["top-left", "top-center", "top-right", "middle-left", "center", "middle-right", "bottom-left", "bottom-center", "bottom-right"]
    );
    for (place, (fx, fy)) in Place::ALL.into_iter().zip(FRACTIONS) {
        let (column, row) = match place {
            Place::TopLeft => (0.0, 1.0),
            Place::TopCenter => (0.5, 1.0),
            Place::TopRight => (1.0, 1.0),
            Place::MiddleLeft => (0.0, 0.5),
            Place::Center => (0.5, 0.5),
            Place::MiddleRight => (1.0, 0.5),
            Place::BottomLeft => (0.0, 0.0),
            Place::BottomCenter => (0.5, 0.0),
            Place::BottomRight => (1.0, 0.0),
        };
        assert_eq!((fx, fy), (column, row), "{}", place.name());
    }
}

/// A box 2 by 1 turned a quarter, its own corner at (5, 1): its length goes up the page.
fn turned() -> Basis {
    Basis { origin: (5.0, 1.0), ex: (0.0, 1.0), ey: (-1.0, 0.0), w: 2.0, h: 1.0 }
}

#[test]
fn the_places_of_a_turned_box_turn_with_it() {
    let places = places_of(Some(turned()), None);
    let at = |name: &str| places.iter().find(|(p, _)| p.name() == name).map(|(_, at)| *at).unwrap();
    assert_eq!(at("bottom-left"), (5.0, 1.0));
    assert_eq!(at("bottom-right"), (5.0, 3.0));
    assert_eq!(at("top-left"), (4.0, 1.0));
    assert_eq!(at("center"), (4.5, 2.0));
}

#[test]
fn the_places_of_several_shapes_are_those_of_their_joint_box_on_the_page() {
    let places = places_of(None, Some(((1.0, 2.0), (5.0, 4.0))));
    let at = |name: &str| places.iter().find(|(p, _)| p.name() == name).map(|(_, at)| *at).unwrap();
    assert_eq!((at("bottom-left"), at("top-right"), at("center")), ((1.0, 2.0), (5.0, 4.0), (3.0, 3.0)));
}

#[test]
fn a_place_is_the_nearest_within_the_strength_and_none_beyond() {
    let places = places_of(Some(Basis { origin: (0.0, 0.0), ex: (1.0, 0.0), ey: (0.0, 1.0), w: 2.0, h: 1.0 }), None);
    // 96 points to an inch; 10 points is a tenth of an inch less a bit.
    let near = nearest_place(&places, (0.05, 0.05), 96.0, 10);
    assert_eq!(near, Some((Place::BottomLeft, (0.0, 0.0))));
    assert_eq!(nearest_place(&places, (0.2, 0.2), 96.0, 10), None, "19 points off");
    assert_eq!(nearest_place(&places, (0.05, 0.05), 96.0, 0), None, "a strength of nothing pulls nothing");
    assert_eq!(nearest_place(&places, (0.05, 0.05), 0.0, 10), None, "no zoom");
    assert_eq!(nearest_place(&places, (f64::NAN, 0.0), 96.0, 10), None, "not a number");
}

#[test]
fn of_two_places_in_reach_the_nearer() {
    let places = places_of(Some(Basis { origin: (0.0, 0.0), ex: (1.0, 0.0), ey: (0.0, 1.0), w: 0.1, h: 0.1 }), None);
    assert_eq!(nearest_place(&places, (0.01, 0.0), 96.0, 40).map(|(p, _)| p), Some(Place::BottomLeft));
    assert_eq!(nearest_place(&places, (0.04, 0.0), 96.0, 40).map(|(p, _)| p), Some(Place::BottomCenter));
}

#[test]
fn a_point_on_one_of_the_nine_has_its_name_and_any_other_has_none() {
    assert_eq!(place_of((0.0, 0.0), 2.0, 1.0), Some(Place::BottomLeft));
    assert_eq!(place_of((1.0, 0.5), 2.0, 1.0), Some(Place::Center));
    assert_eq!(place_of((2.0, 1.0), 2.0, 1.0), Some(Place::TopRight));
    assert_eq!(place_of((1.0 + 1.0e-9, 0.5 - 1.0e-9), 2.0, 1.0), Some(Place::Center), "to a millionth of an inch");
    assert_eq!(place_of((1.0, 0.8), 2.0, 1.0), None);
    assert_eq!(place_of((f64::NAN, 0.0), 2.0, 1.0), None);
}

#[test]
fn a_box_with_no_size_names_one_place_for_all_its_points() {
    // Every place of a box with no size is the same point; the first in the engine's order names it.
    assert_eq!(place_of((0.0, 0.0), 0.0, 0.0), Some(Place::TopLeft));
}

#[test]
fn the_box_a_pointer_is_inside_includes_its_edge_and_turns_either_way() {
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];
    let backwards = [(0.0, 1.0), (2.0, 1.0), (2.0, 0.0), (0.0, 0.0)];
    for corners in [square, backwards] {
        assert!(inside_box(&corners, (1.0, 0.5)));
        assert!(inside_box(&corners, (2.0, 0.5)), "on an edge");
        assert!(!inside_box(&corners, (2.1, 0.5)));
        assert!(!inside_box(&corners, (1.0, -0.1)));
    }
}
