//! The `units` of a group: its lengths to which the markup gives another unit, on its entry of the document
//! file in a package and on the automatic style of its own in a flat drawing. The reader measures a group by its members, in the units of the first.

use diacraft_doc::{Document, Owner, Shape, Sheet};

use super::written::{named, spelled};
use super::{Of, Unit, Units, entries, lengths};
use crate::read::values::units::LenUnit;
use crate::write::elements::groups::KeptFrame;
use crate::write::markup::lengths::unit_of_suffix;

/// The data of the own style of the group `shape` of the page `owner`: its kept frame and, in a flat drawing, which has no document file, its
/// `units`. `styled` says that the group's style cells are written natively.
pub(crate) fn flat_style_data(
    kept: Option<KeptFrame>,
    (shape, owner): (&Shape, Owner),
    (flat, doc): (bool, &Document),
    styled: bool,
) -> Vec<(String, String)> {
    let mut data = kept.map(|frame| frame.attrs()).unwrap_or_default();
    let page = match owner {
        Owner::Page(id) if flat => doc.page(id),
        _ => None,
    };
    if let Some(page) = page {
        let none = Sheet::default();
        let native = if styled { &*shape.sheet } else { &none };
        entries::put_attr(&of_group(shape, native, &page.sheet), &mut data);
    }
    data
}

/// The list for the group `shape` on a page of the sheet `page`. A frame or glue cell is named where its unit is not the one the markup gives the
/// first member, and where it is not the member's own, which the member's `units` give back. `native` holds the cells the group's own style says.
pub(crate) fn of_group(shape: &Shape, native: &Sheet, page: &Sheet) -> Units {
    let mut first = shape;
    while let Some(member) = first.children.iter().find(|member| !member.del) {
        first = member;
    }
    let write = written_unit(page);
    let (markup, member) = (markup_units(first, &write), own_units(first));
    let frame = |model: &Unit, vertical: bool| {
        let (markup, member) = if vertical { (&markup.1, &member.1) } else { (&markup.0, &member.0) };
        let member = member.clone().unwrap_or_default();
        if lengths::same(model, markup) { member } else { markup.clone() }
    };
    let own = |name: &str| {
        if lengths::stands_alone(Of::Shape, name) {
            let model = shape.sheet.cells.get(name)?.unit.clone();
            return Some(frame(&model, matches!(name, "PinY" | "Height" | "LocPinY")));
        }
        // A style cell is written in its own unit where a length can spell it, and else in the page's.
        Some(spelled(&native.cells.get(name)?.unit).unwrap_or_else(|| write.clone()))
    };
    lengths::list(&shape.sheet, Of::Shape, own, |section, at, name| {
        let held = section.name.as_str() == "Connection" && native.sections.iter().any(|s| s.name == section.name);
        let model = section.rows.get(at).filter(|_| held)?.cells.get(name)?.unit.clone();
        Some(frame(&model, name == "Y"))
    })
}

/// The unit a save writes a new length of a page in: the one its width shows, else centimetres.
fn written_unit(page: &Sheet) -> Unit {
    page.cells.get("PageWidth").and_then(|width| spelled(&width.unit)).unwrap_or_else(|| named(LenUnit::Cm))
}

/// The units the markup gives the `Width` and `Height` of `shape`: those its element was read with, else, of a shape read from an `.odg`, its cells',
/// else the one a new length is written in.
fn markup_units(shape: &Shape, write: &Unit) -> (Unit, Unit) {
    let odf = shape.ext.get().map(|data| &data.odf);
    let held = |names: [&str; 2]| names.iter().find_map(|name| odf?.units.get(name)).and_then(unit_of_suffix).map(named);
    let read = odf.is_some_and(|odf| !odf.held.is_empty());
    let (width, height) = if read { own_units(shape) } else { (None, None) };
    let width = held(["svg:width", "svg:x1"]).or(width).unwrap_or_else(|| write.clone());
    (width, held(["svg:height", "svg:y1"]).or(height).unwrap_or_else(|| write.clone()))
}

/// The units of the `Width` and `Height` of `shape`, or of its `BeginX` for one with neither, where a length can spell them: those the reader
/// measures a group round it in. A side with neither is `None`.
fn own_units(shape: &Shape) -> (Option<Unit>, Option<Unit>) {
    let unit = |name: &str| spelled(&shape.sheet.cells.get(name)?.unit);
    (unit("Width").or_else(|| unit("BeginX")), unit("Height").or_else(|| unit("BeginX")))
}
