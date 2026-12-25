//! The yellow diamond: the handle of a callout's leader and of a shape's control row.

use egui::{Color32, Painter, Pos2, Shape, Stroke, vec2};

use crate::window::theme::Tokens;

/// Half the diagonal of the diamond, in points.
const HALF: f32 = 6.5;

/// Paints a diamond of `face` with an edge of `ink` at `at`, with a ring of the handle's white round it; nothing at a place that is not finite.
pub(in crate::edit) fn paint_diamond(painter: &Painter, t: &Tokens, at: Pos2, face: Color32, ink: Color32) {
    if !(at.x.is_finite() && at.y.is_finite()) {
        return;
    }
    let corners = |half: f32| vec![at + vec2(0.0, -half), at + vec2(half, 0.0), at + vec2(0.0, half), at + vec2(-half, 0.0)];
    painter.add(Shape::convex_polygon(corners(HALF + 1.5), t.handle_fill, Stroke::NONE));
    painter.add(Shape::convex_polygon(corners(HALF), face, Stroke::new(1.0, ink)));
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/overlay/diamond/tests.rs"]
mod tests;
