use kurbo::Vec2;

use super::geometry::axes_of as singular;
use super::*;

#[track_caller]
fn close(got: f64, want: f64) {
    assert!((got - want).abs() < 1.0e-9, "{got}, wanted {want}");
}

#[test]
fn an_axis_turned_past_upright_is_brought_back_by_a_half_turn_when_mirrored() {
    use std::f64::consts::{FRAC_PI_2, PI};
    close(turn(Axes { x: Vec2::new(1.0, 0.0), mirrored: false }), 0.0);
    close(turn(Axes { x: Vec2::new(0.0, 1.0), mirrored: false }), -FRAC_PI_2);
    close(turn(Axes { x: Vec2::new(-1.0, 0.0), mirrored: false }), PI);
    close(turn(Axes { x: Vec2::new(-1.0, 0.0), mirrored: true }), 0.0);
    close(turn(Axes { x: Vec2::new(0.0, -3.0), mirrored: true }), FRAC_PI_2);
}

#[test]
fn the_singular_values_and_turn_of_an_ellipse_follow_its_map() {
    let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    let (a, b, turn) = singular(Vec2::new(2.0 * c, 2.0 * s), Vec2::new(-s, c));
    close(a, 2.0);
    close(b, 1.0);
    close(turn, 30f64.to_radians());
    // A circle has no turn.
    let (a, b, turn) = singular(Vec2::new(c, s), Vec2::new(-s, c));
    close(a, 1.0);
    close(b, 1.0);
    close(turn, 0.0);
    // A mirrored one is the same ellipse.
    let (a, b, turn) = singular(Vec2::new(3.0, 0.0), Vec2::new(0.0, -1.0));
    close(a, 3.0);
    close(b, 1.0);
    close(turn, 0.0);
}
