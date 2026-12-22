//! Which connector a shape lands on: the switch of the second row, and the test of a leg that a box came to meet.
//!
//! **Not proved here:** what the scene reports (`route_scene`, hash maps and the walk of a page), and the route the connector is given then (`settle`). Their tests hold them.

use super::*;
use crate::draw::route_scene::LegsState;

fn any_setting() -> Reroute {
    match kani::any::<u8>() % 4 {
        0 => Reroute::Freely,
        1 => Reroute::AsNeeded,
        2 => Reroute::Never,
        _ => Reroute::OnCrossover,
    }
}

fn any_style() -> PathStyle {
    match kani::any::<u8>() % 4 {
        0 => PathStyle::RightAngle,
        1 => PathStyle::Straight,
        2 => PathStyle::Curved,
        _ => PathStyle::CentreToCentre,
    }
}

fn facts(ours: bool, setting: Reroute, style: PathStyle, legs: Vec<(Point, Point)>) -> ConnectorFacts {
    ConnectorFacts { id: 1, ours, wired: true, rows: legs.len() + 1, state: LegsState::Read, setting, style, glue: [None, None], legs }
}

/// `goes_round` over every connector it is asked about: one of DiaCraft's, set to reroute freely or as needed, drawn with right angles or curved, and no other.
#[kani::proof]
fn a_connector_goes_round_a_shape_only_when_it_is_ours_set_freely_or_as_needed_and_right_angle_or_curved() {
    let (ours, setting, style): (bool, Reroute, PathStyle) = (kani::any(), any_setting(), any_style());
    let set = matches!(setting, Reroute::Freely | Reroute::AsNeeded);
    let drawn = matches!(style, PathStyle::RightAngle | PathStyle::Curved);
    assert!(goes_round(&facts(ours, setting, style, Vec::new())) == (ours && set && drawn));
}

/// `lands` for a connector of one leg whose begin is any place in a box of 2 by 2 at the origin, and whose end is outside it, with the box letting either kind of leg through or not: a
/// box that holds an end lands on nothing.
#[kani::proof]
fn a_shape_lands_on_no_leg_with_an_end_in_its_box() {
    let (x, y): (f64, f64) = (kani::any(), kani::any());
    let rect = Rect { x0: 0.0, y0: 0.0, x1: 2.0, y1: 2.0 };
    let (a, b) = (Point::new(x, y), Point::new(10.0, 10.0));
    kani::assume(holds(&rect, a));
    let obstacle = Obstacle { id: 5, rect, pass_level: kani::any(), pass_upright: kani::any() };
    let k = facts(true, Reroute::Freely, PathStyle::RightAngle, vec![(a, b)]);
    assert!(!lands(&k, &obstacle, None));
    assert!(!lands(&k, &obstacle, Some(&obstacle)));
}
