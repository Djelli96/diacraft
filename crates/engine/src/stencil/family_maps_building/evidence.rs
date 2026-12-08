//! **Evidence measured from a reference point** (item 10): an evidence marker's handle "Connect to Reference Point"
//! draws a measuring line from the marker's middle, and the marker's data hold the distance and the angle to the handle and its horizontal and vertical offsets.
//!
//! * Our rule: the four rows are formulas of the handle (`Prop.Distance`, `Prop.Angle`, `Prop.horizontal`, `Prop.Vertical`), so they follow every drag and every
//!   move of what the handle holds to. Hide Reference Line turns the line off and keeps the data.
//! * Our rule (the reference glues the handle, which DiaCraft's handles do not do): a drag of the handle that ends on a shape whose master is a Reference point
//!   writes the handle's place as formulas of that shape's pin, so the line and the data follow the reference point when it moves. The place is taken in the page's axes from the
//!   marker's box: a marker turned or flipped measures as if it were upright (named in `docs/gaps.md`). A drag that ends anywhere else is the generic one.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, Shape, SheetRef};

use crate::stencil::{flagged_section, put, row};

/// The handle that measures: the first one of an evidence marker.
pub(super) const HANDLE: &str = "Row_1";

/// The `User` cell that hides the measuring line.
pub(super) const HIDE: &str = "HideReferenceLine";

/// The name of the master a measuring handle holds to.
const REFERENCE: &str = "Reference point";

fn length(text: &str, unit: &str) -> Cell {
    Cell::with_formula(text, None).with_unit(unit)
}

/// The measuring line and the measured rows of an evidence marker.
pub(super) fn finish(shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let at = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count();
    let mut section = flagged_section(u32::try_from(at).unwrap_or(0), false);
    put(&mut section.cells, "NoShow", Cell::with_formula(&format!("User.{HIDE}"), None));
    section.append_row(row(1, Some("MoveTo"), vec![("X", length("Width*0.5", "IN")), ("Y", length("Height*0.5", "IN"))]));
    section.append_row(row(
        2,
        Some("LineTo"),
        vec![("X", length(&format!("Controls.{HANDLE}"), "IN")), ("Y", length(&format!("Controls.{HANDLE}.Y"), "IN"))],
    ));
    sheet.insert_section(usize::MAX, Arc::new(section));
    let dx = format!("(Controls.{HANDLE}-Width*0.5)");
    let dy = format!("(Controls.{HANDLE}.Y-Height*0.5)");
    for (name, formula, unit) in [
        ("Distance", format!("SQRT({dx}^2+{dy}^2)"), "MM"),
        ("Angle", format!("ATAN2({dy},{dx})"), "DEG"),
        ("horizontal", dx.clone(), "MM"),
        ("Vertical", dy.clone(), "MM"),
    ] {
        let held = sheet.sections.iter().any(|s| s.name.as_str() == "Property" && s.rows.iter().any(|r| r.name.as_deref() == Some(name)));
        if held {
            let written = sheet.set_cell(&CellAddr::in_row("Property", None, RowKey::name(name), "Value"), length(&formula, unit));
            debug_assert!(written.is_ok(), "{written:?}");
        }
    }
}

/// The writes of a drag of an evidence marker's measuring handle that ends on a Reference point; `None` for any other drag.
pub(super) fn control_drag_writes(doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<serde_json::Value> {
    if row != HANDLE {
        return None;
    }
    let at = doc.find_shape(Owner::Page(page), id)?;
    let res = Resolver::new(doc);
    let number = |sheet: &SheetRef, addr: CellAddr| res.resolve(sheet, &addr)?.value.cell?.value.as_ref()?.number();
    let me = SheetRef::Shape(at);
    let (pin_x, pin_y) = (number(&me, CellAddr::direct("PinX"))?, number(&me, CellAddr::direct("PinY"))?);
    let (loc_x, loc_y) = (number(&me, CellAddr::direct("LocPinX"))?, number(&me, CellAddr::direct("LocPinY"))?);
    let hx = number(&me, CellAddr::in_row("Control", None, RowKey::name(HANDLE), "X"))?;
    let hy = number(&me, CellAddr::in_row("Control", None, RowKey::name(HANDLE), "Y"))?;
    let (px, py) = (pin_x - loc_x + hx + delta.0, pin_y - loc_y + hy + delta.1);
    if !(px.is_finite() && py.is_finite()) {
        return None;
    }
    let page_shapes = &doc.page(page)?.shapes;
    let target = page_shapes.iter().filter(|s| s.id != id).find(|shape| {
        let is_reference =
            shape.master.and_then(|m| doc.master(m)).is_some_and(|m| m.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(REFERENCE)));
        if !is_reference {
            return false;
        }
        let Some(found) = doc.find_shape(Owner::Page(page), shape.id) else { return false };
        let sheet = SheetRef::Shape(found);
        let cell = |name: &str| number(&sheet, CellAddr::direct(name));
        let (Some(x), Some(y), Some(w), Some(h)) = (cell("PinX"), cell("PinY"), cell("Width"), cell("Height")) else { return false };
        let (Some(lx), Some(ly)) = (cell("LocPinX"), cell("LocPinY")) else { return false };
        // Let go on the shape's box, which the page's axes give (a Reference point is not turned).
        let (left, bottom) = (x - lx, y - ly);
        (left - 1e-9..=left + w + 1e-9).contains(&px) && (bottom - 1e-9..=bottom + h + 1e-9).contains(&py)
    })?;
    let n = target.id;
    Some(serde_json::json!({"writes": [
        {"page": page, "id": id, "cell": format!("Controls.{HANDLE}.X"), "formula": format!("Sheet.{n}!PinX-PinX+LocPinX")},
        {"page": page, "id": id, "cell": format!("Controls.{HANDLE}.Y"), "formula": format!("Sheet.{n}!PinY-PinY+LocPinY")}
    ]}))
}
