//! **What the drag laws and the joins of the hooks share about the frames of shapes**: the forms that carry a point of a shape to the page through its turn and its flips, the hold of a control handle on a
//! point of another shape, and the move of a pin that keeps the left edge of a shape where it is.

use diacraft_doc::{CellAddr, Document, SheetRef};
use serde_json::{Value, json};

use crate::draw::Reader;
use crate::draw::sheet::{Write, apply};
use crate::sheetview::Target;

/// Two lengths nearer than this are the same: no cell is written for a difference that is none.
pub(super) const SAME: f64 = 1e-9;

/// A length of the shape: 0 where it reads none or a value that is no number.
pub(super) fn finite(n: f64) -> f64 {
    if n.is_finite() { n } else { 0.0 }
}

/// The offset of the point `(x, y)` of a shape from its local pin, as its flips leave it, in formulas. `shape` prefixes the cells of another shape (`Sheet.<id>!`, or "" for the shape that holds the
/// formula) and `(flip_x, flip_y)` are the signs of its `FlipX` and `FlipY`, constants or formulas.
pub(super) fn from_pin(shape: &str, (x, y): (&str, &str), (flip_x, flip_y): (&str, &str)) -> (String, String) {
    (format!("({flip_x}*({shape}{x}-{shape}LocPinX))"), format!("({flip_y}*({shape}{y}-{shape}LocPinY))"))
}

/// The offset `(x, y)` turned by the angle the formula `angle` reads: the two terms of the offset on the page.
pub(super) fn turned((x, y): &(String, String), angle: &str) -> (String, String) {
    (format!("{x}*COS({angle})-{y}*SIN({angle})"), format!("{x}*SIN({angle})+{y}*COS({angle})"))
}

/// The writes that hold the control handle `row` of the shape `id` on the point `(x, y)` of the shape `n` (formulas of that shape's cells), carried into the frame of the shape that has the handle:
/// the handle follows that point as either shape moves, turns, flips or changes size.
pub(super) fn held_on(page: u32, id: u32, row: &str, n: u32, (x, y): (&str, &str)) -> Value {
    let point = format!("LOCTOLOC(PNT(Sheet.{n}!{x},Sheet.{n}!{y}),Sheet.{n}!Width,Width)");
    json!({"writes": [
        {"page": page, "id": id, "cell": format!("Controls.{row}.X"), "formula": format!("PNTX({point})")},
        {"page": page, "id": id, "cell": format!("Controls.{row}.Y"), "formula": format!("PNTY({point})")},
    ]})
}

/// The `LocPinX` the shape `id` reads once its `Width` is `new`: written as a drag writes it, past any lock, on a copy of the drawing (which shares everything but what is written).
fn local_pin_after(doc: &Document, page: u32, id: u32, sheet: &SheetRef, new: f64) -> Option<f64> {
    let target = Target::from_params(&json!({ "page": page, "id": id })).ok()?;
    let width = Write { target, addr: CellAddr::direct("Width"), text: format!("{new} in"), force: true };
    let mut tried = doc.clone();
    apply(&mut tried, &[width], true).ok()?;
    Some(Reader::new(&tried).number(sheet, "LocPinX")).filter(|pin| pin.is_finite())
}

/// The writes of `PinX` and `PinY` of the shape `id` that keep its left edge where it is as its `Width` becomes `width`: the pin goes along the shape's own x axis as far as the
/// local pin does, whatever the formula of `LocPinX` (a ShapeSheet edit may make it any). Where that cannot be tried, the local pin is taken to keep its share of the width, as the masters' do. Empty
/// where the pin does not move; `None` where the width or the pin is not a number. The writes are forced past a guard. A move lock keeps its axis of the pin: the shape then grows about
/// the pin along that axis.
pub(super) fn keeping_left_edge(doc: &Document, page: u32, id: u32, sheet: &SheetRef, width: f64) -> Option<Vec<Value>> {
    let read = Reader::new(doc);
    let (old_width, pin_x, pin_y) = (read.number(sheet, "Width"), read.number(sheet, "PinX"), read.number(sheet, "PinY"));
    if !(old_width.is_finite() && pin_x.is_finite() && pin_y.is_finite()) {
        return None;
    }
    let old_pin = finite(read.number(sheet, "LocPinX"));
    let share = if old_width > SAME { old_pin / old_width } else { 0.5 };
    let along = local_pin_after(doc, page, id, sheet, width).map_or_else(|| (width - old_width) * finite(share), |new_pin| new_pin - old_pin);
    let angle = finite(read.number(sheet, "Angle"));
    let mirrored = if read.number(sheet, "FlipX") != 0.0 { -1.0 } else { 1.0 };
    let (move_x, move_y) = (along * angle.cos() * mirrored, along * angle.sin() * mirrored);
    let write = |cell: &str, formula: String| json!({"page": page, "id": id, "cell": cell, "formula": formula, "force": true});
    let free = |lock: &str| {
        let on = read.number(sheet, lock);
        !(on.is_finite() && on != 0.0)
    };
    let mut writes = Vec::new();
    if move_x.abs() > SAME && free("LockMoveX") {
        writes.push(write("PinX", format!("{} in", pin_x + move_x)));
    }
    if move_y.abs() > SAME && free("LockMoveY") {
        writes.push(write("PinY", format!("{} in", pin_y + move_y)));
    }
    Some(writes)
}
