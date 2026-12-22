//! Where the mini toolbar stands beside the right-click menu: above it, below it, or above it with the menu moved down.

use egui::{Pos2, Rect, Vec2, pos2};

/// The pixels between the strip and the menu.
pub(crate) const GAP: f32 = 8.0;

/// The pixels the strip keeps from the window's right edge when it is moved left.
pub(crate) const EDGE: f32 = 4.0;

/// Which side of the menu the strip stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// The strip's bottom edge is [`GAP`] above the menu's top edge.
    Above,
    /// The strip's top edge is [`GAP`] below the menu's bottom edge.
    Below,
    /// There is room on neither side: the menu is moved down until the strip stands above it.
    Moved,
}

/// Where the strip is, and where the menu must be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placed {
    /// The strip's top left corner.
    pub strip: Pos2,
    pub side: Side,
    /// The top edge the menu is moved to, for [`Side::Moved`].
    pub menu_top: Option<f32>,
}

/// The strip's left edge beside a menu whose left edge is `menu_left`: the menu's, moved left until the strip is [`EDGE`] points inside the window's right edge, and never left of the window.
fn left_edge(window: Rect, menu_left: f32, strip_width: f32) -> f32 {
    menu_left.min(window.right() - EDGE - strip_width).max(window.left())
}

/// Whether `rect` is a plain finite rectangle.
fn plain(rect: Rect) -> bool {
    rect.min.is_finite() && rect.max.is_finite() && rect.width() >= 0.0 && rect.height() >= 0.0
}

/// The place of a strip of `strip` points in a window `window` beside a menu at `menu`. With a window or a menu that is not a plain finite rectangle the strip stands in the window's
/// top left corner.
pub(crate) fn place(window: Rect, menu: Rect, strip: Vec2) -> Placed {
    if !plain(window) || !plain(menu) || !strip.is_finite() || strip.x < 0.0 || strip.y < 0.0 {
        return Placed { strip: window.min, side: Side::Above, menu_top: None };
    }
    let left = left_edge(window, menu.left(), strip.x);
    let above = menu.top() - GAP - strip.y;
    if above >= window.top() {
        return Placed { strip: pos2(left, above), side: Side::Above, menu_top: None };
    }
    let below = menu.bottom() + GAP;
    if below + strip.y <= window.bottom() {
        return Placed { strip: pos2(left, below), side: Side::Below, menu_top: None };
    }
    Placed { strip: pos2(left, window.top()), side: Side::Moved, menu_top: Some(window.top() + strip.y + GAP) }
}

/// The place of the strip once the menu was moved down to `menu_top`: the strip keeps standing above it, however the menu's size changes after (a pass that placed it afresh would see room
/// above the moved menu and let it go back).
pub(crate) fn kept(window: Rect, menu_left: f32, menu_top: f32, strip: Vec2) -> Placed {
    if !plain(window) || !menu_left.is_finite() || !menu_top.is_finite() || !strip.is_finite() {
        return Placed { strip: window.min, side: Side::Moved, menu_top: Some(menu_top) };
    }
    Placed { strip: pos2(left_edge(window, menu_left, strip.x), menu_top - GAP - strip.y), side: Side::Moved, menu_top: Some(menu_top) }
}
