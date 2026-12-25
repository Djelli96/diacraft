use egui::epaint::{Mesh, TessellationOptions, Tessellator};
use egui::{Color32, Pos2, Shape, Stroke, pos2};

use super::{MITRE_LIMIT, closed_outline};

/// The pen of the tests: the width of a stencil tile's.
fn pen() -> Stroke {
    Stroke::new(1.35, Color32::WHITE)
}

/// The farthest, in points, a corner of an outline drawn in `width` may go beyond the box of its points widened by the width: a mitre at its limit, its offset the
/// half width of the line with half a pixel of its smooth edge (one pixel to a point).
pub(crate) fn reach(width: f32) -> f32 {
    MITRE_LIMIT * (width + 1.0) * 0.5 - width + 0.05
}

/// How far, in points, the mesh of each path of `shape` goes beyond the box of that path's points widened by the width of its line, at one pixel to a point: 0 where it
/// stays inside. A point that is no number goes without end.
pub(crate) fn overshoot(shape: &Shape) -> f32 {
    match shape {
        Shape::Vec(shapes) => shapes.iter().map(overshoot).fold(0.0, f32::max),
        Shape::Path(path) if path.stroke.width > 0.0 => {
            let mut mesh = Mesh::default();
            Tessellator::new(1.0, TessellationOptions::default(), [1, 1], Vec::new()).tessellate_path(path, &mut mesh);
            let inside = egui::Rect::from_points(&path.points).expand(path.stroke.width);
            mesh.vertices.iter().map(|v| beyond(inside, v.pos)).fold(0.0, f32::max)
        }
        _ => 0.0,
    }
}

fn beyond(inside: egui::Rect, at: Pos2) -> f32 {
    if !(at.x.is_finite() && at.y.is_finite()) {
        return f32::INFINITY;
    }
    (inside.min.x - at.x).max(at.x - inside.max.x).max(inside.min.y - at.y).max(at.y - inside.max.y).max(0.0)
}

/// The points of the cubic curve from `a` over `b` and `c` to `d`, in eight straight pieces, without `a`.
fn curve([a, b, c, d]: [Pos2; 4]) -> Vec<Pos2> {
    let at = |t: f32| {
        let u = 1.0 - t;
        (a.to_vec2() * (u * u * u) + b.to_vec2() * (3.0 * u * u * t) + c.to_vec2() * (3.0 * u * t * t) + d.to_vec2() * (t * t * t)).to_pos2()
    };
    (1..=8_u8).map(|n| at(f32::from(n) / 8.0)).collect()
}

/// A closed outline with a point made of two curves that meet head on at (60, 30): one comes in going right and the other leaves going left. It comes back to where it began.
fn cusp() -> Vec<Pos2> {
    let tip = pos2(60.0, 30.0);
    let start = pos2(40.0, 10.0);
    let mut points = vec![start];
    points.extend(curve([start, pos2(40.0, 30.0), pos2(50.0, 30.0), tip]));
    points.extend(curve([tip, pos2(50.0, 30.0), pos2(48.0, 34.0), pos2(48.0, 40.0)]));
    points.extend([pos2(20.0, 40.0), start]);
    points
}

#[test]
fn a_cusp_where_two_curves_meet_head_on_has_no_spike() {
    let painters = overshoot(&Shape::closed_line(cusp(), pen()));
    assert!(painters > 3.0 * reach(pen().width), "the painter's own closed path spikes at the cusp: {painters}");
    let drawn = overshoot(&closed_outline(cusp(), pen()));
    assert!(drawn <= reach(pen().width), "the outline goes {drawn} points beyond its box");
}

#[test]
fn an_outline_with_no_corner_past_the_limit_is_the_painters_own_closed_path() {
    // A square, an equilateral triangle, and a point of 30 degrees, which turns by 150 degrees: each stays one closed path.
    let square = vec![pos2(0.0, 0.0), pos2(20.0, 0.0), pos2(20.0, 20.0), pos2(0.0, 20.0), pos2(0.0, 0.0)];
    let triangle = vec![pos2(0.0, 0.0), pos2(20.0, 0.0), pos2(10.0, 17.320_508)];
    let narrow = vec![pos2(0.0, 0.0), pos2(40.0, 10.717_968), pos2(0.0, 21.435_935)];
    for points in [square, triangle, narrow] {
        assert_eq!(closed_outline(points.clone(), pen()), Shape::closed_line(points, pen()));
    }
}

#[test]
fn a_point_of_twenty_degrees_is_cut_into_line_ends() {
    // It turns by 160 degrees, past the limit, where a mitre would reach nearly six half widths.
    let needle = vec![pos2(0.0, 0.0), pos2(40.0, 7.053_078), pos2(0.0, 14.106_156)];
    assert_ne!(closed_outline(needle.clone(), pen()), Shape::closed_line(needle.clone(), pen()));
    assert!(overshoot(&closed_outline(needle, pen())) <= reach(pen().width));
}

#[test]
fn a_line_that_goes_and_comes_back_on_itself_stays_by_its_box() {
    let there_and_back = vec![pos2(0.0, 0.0), pos2(20.0, 0.0), pos2(10.0, 0.0)];
    let drawn = overshoot(&closed_outline(there_and_back, pen()));
    assert!(drawn <= reach(pen().width), "{drawn}");
}

#[test]
fn an_outline_that_begins_with_one_point_three_times_is_drawn_in_numbers() {
    // The painter divides nothing by nothing at such a start, and the outline would lose the sides that meet there.
    let from = pos2(10.0, 10.0);
    let outline = vec![from, from, from, pos2(30.0, 10.0), pos2(30.0, 30.0), from];
    assert!(overshoot(&Shape::closed_line(outline.clone(), pen())).is_infinite(), "the painter's own closed path holds a point that is no number");
    let drawn = overshoot(&closed_outline(outline, pen()));
    assert!(drawn <= reach(pen().width), "{drawn}");
}
