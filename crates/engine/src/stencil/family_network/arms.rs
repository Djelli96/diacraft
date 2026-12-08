//! **The backbones' arms** (and M8 of Ethernet and Ring network, and the 3-D files' backbones and Cloud): each of the shape's
//! "Connect To Network Device" control handles is one arm, a straight line from the backbone to the handle, a run of the one section the arms share. While the handle lies on the
//! backbone, or where the drop puts it, the arm runs from its place on the backbone to the same place and draws nothing (the arms lie folded on drop); dragged out, it is a line from the nearest place of the bar, or of the ring towards the handle, to the handle; **dropped on a shape, it glues to that shape's centre** and
//! follows it when the shape moves (ours, from the documented use: "drag a control handle out to a device and drop it on the middle of the device shape").
//!
//! The glue is a drag law of the master's own ([`arm_writes`]): the handle's cells read the other shape's centre through `LOCTOLOC`, so a recalculation carries it. A drop on
//! no shape is the generic drag.

use serde_json::{Value, json};

use super::super::family_general::figure::{E, Facts, Path, Pen, Seg};
use super::kit::{self, WHOLE, oval, rect};
use crate::stencil::MasterSpec;
use crate::stencil::network::glyphs;

/// Draws a backbone (the bar of Ethernet, the ring of Ring network, the 3-D files' Cloud) and one arm for each of its "Connect To Network Device" handles: the handles come first in
/// the `Control` section.
pub(super) fn draw(local: &str, facts: &Facts, arms: usize, p: &mut Pen) {
    let three_d = facts.id.contains("-3d.");
    let body = if three_d && local != "cloud" { kit::block(p) } else { WHOLE };
    let round = local != "ethernet";
    match local {
        "ethernet" => p.path(rect(body, 0.0, 0.2, 1.0, 0.8)),
        "cloud" => kit::glyph(p, glyphs::cloud(), glyphs::CLOUD, WHOLE, facts.metric_inches()),
        _ => p.path(oval(body, 0.5, 0.5, 0.45, 0.45).open()),
    }
    // The arms are the runs of one section: a section each would pass the catalogue's cap of 64 sections. A folded arm runs from its place on the backbone to the same place: no line.
    let mut segs = Vec::with_capacity(arms.saturating_mul(2));
    for at in 0..arms.min(facts.handles.len()) {
        let (x, y) = (p.hx(at), p.hy(at));
        let (from_x, from_y, folded) = if round {
            // The place towards the handle on the ring as it is drawn (0.45 of the body each way, in the body's own middle), or on the ellipse of the box for the Cloud.
            let reach = if local == "cloud" { 0.5 } else { 0.45 };
            let n = crate::stencil::number_text;
            let (cx, cy) = (n(body.sx(0.5)), n(body.sy(0.5)));
            let (rx, ry) = (n(body.sx(0.5 + reach) - body.sx(0.5)), n(body.sy(0.5 + reach) - body.sy(0.5)));
            let angle = format!("ATAN2(({y}-Height*{cy})/MAX(Height*{ry},0.0001),({x}-Width*{cx})/MAX(Width*{rx},0.0001))");
            (
                format!("Width*{cx}+Width*{rx}*COS({angle})"),
                format!("Height*{cy}+Height*{ry}*SIN({angle})"),
                format!("(({x}-Width*{cx})/MAX(Width*{rx},0.0001))^2+(({y}-Height*{cy})/MAX(Height*{ry},0.0001))^2<1"),
            )
        } else {
            // The place of the bar nearest the handle along it.
            (format!("MIN(MAX({x},0),Width)"), "Height*0.5".to_owned(), format!("AND({x}>=0,{x}<=Width,{y}>=0,{y}<=Height)"))
        };
        // Where the drop puts it (M8) the arm lies folded too: a handle the drop places off the bar draws nothing until it is drawn out.
        let (hx, hy) = facts.handles.get(at).map_or((0.5, 0.5), |h| (h.x, h.y));
        let placed =
            format!("AND(ABS({x}-Width*{})<0.000001,ABS({y}-Height*{})<0.000001)", crate::stencil::number_text(hx), crate::stencil::number_text(hy));
        let shut = format!("OR({placed},{folded})");
        segs.push(Seg::Move(E::F(from_x.clone()), E::F(from_y.clone())));
        segs.push(Seg::Line(E::F(format!("IF({shut},{from_x},{x})")), E::F(format!("IF({shut},{from_y},{y})"))));
    }
    if !segs.is_empty() {
        p.path(Path { segs, fill: false, stroke: true, hidden: None });
    }
}

/// The number of the arm the row `row` (`Row_1` and on) is, if it is one of the master's arms.
fn arm_of(facts: &Facts, row: &str) -> Option<usize> {
    let n: usize = row.strip_prefix("Row_")?.parse().ok()?;
    let at = n.checked_sub(1)?;
    facts.handles.get(at).filter(|h| h.glue && h.name.is_none())?;
    Some(at)
}

/// Whether the place `p` is inside the four corners `c` (a convex quadrilateral, in either turn).
fn inside(c: &[(f64, f64); 4], p: (f64, f64)) -> bool {
    let mut sign = 0.0_f64;
    for k in 0..4 {
        let (a, b) = (c[k], c[(k + 1) % 4]);
        let cross = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        if cross.abs() < 1.0e-12 {
            continue;
        }
        if sign == 0.0 {
            sign = cross.signum();
        } else if cross.signum() != sign {
            return false;
        }
    }
    sign != 0.0
}

/// The writes of the drag of an arm of a backbone that ends on another shape: the handle's `X` and `Y` read that shape's centre, carried into the backbone's frame. `None`
/// for a row that is no arm, a master that has none, and a drag that ends on no shape (the generic drag then moves the handle).
pub(in crate::stencil) fn arm_writes(
    spec: &MasterSpec,
    doc: &diacraft_doc::Document,
    page: u32,
    id: u32,
    row: &str,
    delta: (f64, f64),
) -> Option<Value> {
    let (facts, extra) = super::facts_of(spec.id)?;
    if extra.arms == 0 {
        return None;
    }
    let arm = arm_of(facts, row)?;
    let controls = crate::draw::controls::controls_of(doc, page, id).ok()?;
    let handle = controls.handles.get(arm)?;
    let target = (handle.local.0 + delta.0, handle.local.1 + delta.1);
    if !(target.0.is_finite() && target.1.is_finite()) {
        return None;
    }
    // The backbone's corners map its frame to the page; the handle's place on the page is found the same way.
    let own = crate::draw::shape_corners(doc, page, id)?;
    let at = doc.find_shape(diacraft_doc::Owner::Page(page), id)?;
    let res = diacraft_doc::Resolver::new(doc);
    let sheet = diacraft_doc::SheetRef::Shape(at.clone());
    let number = |name: &str| res.resolve(&sheet, &diacraft_doc::CellAddr::direct(name))?.value.cell?.value.as_ref()?.number();
    let (width, height) = (number("Width")?, number("Height")?);
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let (u, v) = (target.0 / width, target.1 / height);
    let point = (own[0].0 + u * (own[1].0 - own[0].0) + v * (own[3].0 - own[0].0), own[0].1 + u * (own[1].1 - own[0].1) + v * (own[3].1 - own[0].1));
    let page_shapes = doc.pages.iter().find(|p| p.id == page)?;
    // The shape on top that holds the place: the last one drawn, not the backbone, not a line (a line's ends may be its master's, as a file holds them).
    // Each is read where it stands in the page's list: the page is not searched again for it.
    let reader = crate::draw::Reader::new(doc);
    let other = page_shapes.shapes.iter().enumerate().rev().filter(|(_, s)| s.id != id).find(|(index, _)| {
        let Ok(index) = u32::try_from(*index) else { return false };
        let place = diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(page), index);
        !reader.is_one_d(&diacraft_doc::SheetRef::Shape(place.clone())) && inside(&reader.corners(&place), point)
    })?;
    let n = other.1.id;
    let centre = format!("LOCTOLOC(PNT(Sheet.{n}!Width*0.5,Sheet.{n}!Height*0.5),Sheet.{n}!Width,Width)");
    Some(json!({"writes": [
        {"page": page, "id": id, "cell": format!("Controls.{row}.X"), "formula": format!("PNTX({centre})")},
        {"page": page, "id": id, "cell": format!("Controls.{row}.Y"), "formula": format!("PNTY({centre})")},
    ]}))
}

#[cfg(test)]
mod tests {
    use super::inside;

    #[test]
    fn a_place_is_inside_a_square_and_outside_past_its_edge() {
        let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        assert!(inside(&square, (1.0, 1.0)));
        assert!(!inside(&square, (3.0, 1.0)));
        assert!(!inside(&square, (1.0, -0.1)));
        let turned = [(0.0, 0.0), (0.0, 2.0), (2.0, 2.0), (2.0, 0.0)];
        assert!(inside(&turned, (1.0, 1.0)), "either turn");
    }
}
