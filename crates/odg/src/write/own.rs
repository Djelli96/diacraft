//! The ownership table in code: which ODF attributes the writer writes, which cells feed each, and
//! what a change to one of those cells does; and the arithmetic that turns the cells of a shape into the attributes of its element and back.
//!
//! **The families.** What a save writes is a few families of attribute, each fed by named cells ([`TABLE`]); everything else of the element
//! stays as the file has it (the last column, "kept"). *Transform* is a shape's place, size and turn (`svg:x`, `svg:y`, `svg:width`,
//! `svg:height`, `draw:transform`; a line's `svg:x1` to `svg:y2`; a circle's `svg:cx`...); *Route* is a connector's path and its ends'
//! glue; *Order* is a shape's place among its sisters (the element's place, and `draw:z-index`). *Geometry* (`draw:enhanced-path` and the
//! other geometry attributes), *Text* and *Style* are the families the table also names and this task does not write: a change to a cell that
//! feeds one is found ([`shape_change`]) and refused as a change the writer does not yet write, never dropped, and writes them.
//! **The editor of attributes writes only attributes of this table** ([`owns`]): one that is not in it is refused, so the table says what the
//! writer writes.
//!
//! **The cells and the page.** A model's lengths are inches and its angles radians, with the page's origin at its lower left and y running
//! up; an element's are in its own units with y running down from the page's top. A shape's *pose* on the page is worked out through
//! every group around it: the frame's centre, the linear part of the turn and flip, and the size. The save compares the pose of
//! the model as it is with the pose of the model as it was read, and writes what differs: nothing, a **translation** (the frame moved and is
//! the same size and turn: the element's translation moves and a shear and every other term stay), or a **reshape** (written whole in the
//! canonical form of R7, dropping a shear with one note).
use crate::write::lengths::same;

    /// A shape's outline (`draw:enhanced-path`, `draw:points`, `svg:d` of a path): not written by this task.
    Geometry,
    /// A shape's text: not written by this task.
    Text,
    /// A shape's styles and every other cell: not written by this task.
/// A row of the table: a family, the attributes it writes, the cells that feed them, and what an edit does.
    /// The cells that feed them: a change to one is a change to the family. The table's column of cells, kept beside the attributes so that the table reads as
    /// the specification's does; the save finds the cells of a family by its own comparisons.
    #[allow(dead_code)]
    pub cells: &'static [&'static str],
/// The ownership table for this task's families.
pub(crate) const TABLE: &[Row] = &[
        cells: &["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height", "Angle", "FlipX", "FlipY"],
        cells: &["BeginX", "BeginY", "EndX", "EndY"],
        cells: &["Geometry", "Connect"],
        cells: &["LayerMember", "Layer"],
    Row {
        family: Family::Order,
        attributes: &["draw:z-index"],
        cells: &[],
        action: Action::Place,
        words: "a change of a shape's place among the others",
    },
        cells: &["Geometry", "Rounding", "FlipX", "FlipY"],
        cells: &[
            "FillPattern",
            "FillForegnd",
            "FillForegndTrans",
            "LinePattern",
            "LineWeight",
            "LineColor",
            "LineColorTrans",
            "LineCap",
            "BeginArrow",
            "BeginArrowSize",
            "EndArrow",
            "EndArrowSize",
            "ShdwPattern",
            "ShapeShdwType",
            "ShdwForegnd",
            "ShdwForegndTrans",
            "ShapeShdwOffsetX",
            "ShapeShdwOffsetY",
            "VerticalAlign",
            "TopMargin",
            "BottomMargin",
            "LeftMargin",
            "RightMargin",
        ],
        cells: &["PageWidth", "PageHeight", "PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin", "PrintPageOrientation"],
        cells: &[
            "Size",
            "Style",
            "Case",
            "Pos",
            "Color",
            "Letterspace",
            "FontScale",
            "Font",
            "AsianFont",
            "ComplexScriptFont",
            "LangID",
            "HorzAlign",
            "Flags",
            "IndLeft",
            "IndRight",
            "IndFirst",
            "SpBefore",
            "SpAfter",
            "SpLine",
        ],
        cells: &crate::extrusion::CELLS,
        cells: &["BevelDepthColor"],
        cells: &["Geometry"],
        cells: &["FlipX", "FlipY"],
    Row { family: Family::Text, attributes: &[], cells: &["Text"], action: Action::Refuse, words: "a change of a shape's text" },
    Row {
        family: Family::Style,
        attributes: &[],
        cells: &["Style"],
        action: Action::Refuse,
        words: "a change of a shape's style or of another cell",
    },
];

/// A place on the page (inches, y up) in millionths of an inch, as DiaCraft's data carries the place an end was written at; `None` for a place that is no number or is past what a length may be.
/// What a change of a 2-D shape's pose is.
/// Whether a style cell the shape holds as an inherited one (`F="Inh"`) shows another value in `b` than in `a`: the file's attribute draws that value, so the change is written
    if a.formula != FormulaSlot::Inherit || b.formula != FormulaSlot::Inherit || super::stylemap::static_cell(name).is_none() {
/// Whether the place of the pin in the frame was edited as a constant: a cell of [`PIN_PLACES`] that has no formula in either sheet and holds another number. The frame
/// has nothing to say of it when the shape stands where it stood (the pin compensating), and the value of a pose cell is the frame's to write: it was no edit at all
// A value made for one shape at a time and given up the same turn, never kept in a collection: a box would be an allocation for each change.
#[allow(clippy::large_enum_variant)]
    Edit { style: Option<super::stylemap::StyleEdit>, geo: Option<GeoEdit>, delta: Option<Tier2Delta> },
    /// Whether the edit changed the shape's shadow: DiaCraft's data of the shadow's cells is then made anew against the style written (`write::shadow`).
/// **The shadow of an inner shadow in an edit** (the owner's ruling (a)): ODF has no inner shadow, so the file says hidden while the shape's shadow is inner and on, whether this
/// edit changed the pattern or only made the shadow inner, and the cell is carried. An edit that makes an inner shadow another kind writes the pattern the model has again.
fn inner_shadow_edit(old: &Sheet, new: &Sheet, edit: &mut super::stylemap::StyleEdit, delta: &mut Tier2Delta) {
    let value = if super::fx::inner_shadow(new) {
        // A file that held the inner shadow already says hidden: nothing to write unless the edit writes the cell.
        if !super::fx::shadow_on(new) || (written.is_none() && super::fx::inner_shadow(old) && super::fx::shadow_on(old)) {
            return;
        }
        super::fx::hidden_shadow()
    } else if super::fx::inner_shadow(old) && written.is_none() {
        let Some(value) = super::stylemap::CellVal::of(cell).ok().or_else(|| super::stylemap::CellVal::cached(cell)) else { return };
fn fx_before(old: &Sheet, new: &Sheet, edit: &mut super::stylemap::StyleEdit, delta: &mut Tier2Delta) {
    // would take, which the file's own fingerprint of the cell would call stale. The cells are compared whatever the box ([`super::fx::fill_of_cells`]); a size change alone
    // renames the definition in [`box_restyle`].
    let (was, is) = (super::fx::fill_of_cells(old), super::fx::fill_of_cells(new));
    if matches!(is, Some(super::fx::Fill::Gradient(_))) && was != is {
        edit.fx = super::fx::fill_of(new);
    } else if matches!(was, Some(super::fx::Fill::Gradient(_))) && !matches!(is, Some(super::fx::Fill::Gradient(_))) {
fn box_restyle(old: &Shape, new: &Shape) -> Option<super::fx::Fill> {
    let is = super::fx::fill_of(&new.sheet).filter(super::fx::Fill::is_gradient)?;
    let was = super::fx::fill_of(&old.sheet)?;
    (was != is && super::fx::fill_of_cells(&old.sheet) == super::fx::fill_of_cells(&new.sheet)).then_some(())?;
fn fx_follow(new: &Sheet, edit: &super::stylemap::StyleEdit, delta: &mut Tier2Delta) {
    // **The ground's transparency follows the marks' only for a hatch** (one `draw:opacity` says the marks' share, and the reader gives the ground the same share where the fill is a hatch over
    // its ground, the owner's ruling (a)): an edit that writes the marks' share says it for the ground of such a fill, so a ground whose share is another is carried, and one the model has
        let read_with_marks = matches!(edit.fx, Some(super::fx::Fill::Hatch(..)));
fn fx_over_stand_in(new: &Sheet, fill: super::fx::Fill, delta: &mut Tier2Delta) {
    let linear = matches!(fill, super::fx::Fill::Gradient(key) if key.dir == 0);
/// changed ([`super::stylemap`]), or why the change is not one the writer writes. Sections are compared whole, row by row, and any that
    use super::stylemap::{CellVal, MARGINS, StyleEdit, ops_for, static_cell};
    let new: &Sheet = new_sheet;
    // A handle's drag changes the cached value of a modifier's formula and not its formula: found by the number, before the sheets are compared.
    let modifiers = modifier_changes(old, new, steps);
    if sheets_same(old, new, route, steps) && modifiers.is_empty() {
        return SheetChange::Same;
    }
    let in_route = |s: &diacraft_doc::Section| route && s.name.as_str() == "Geometry" && s.ix == Some(ROUTE_SECTION);
    let (ka, kb): (Vec<_>, Vec<_>) = (old.sections.iter().filter(|s| !in_route(s)).collect(), new.sections.iter().filter(|s| !in_route(s)).collect());
            _ => return SheetChange::Refuse(WORDS_LINKS),
        }
    }
    // The sections: the outline's (`Geometry`) is told apart, a handle's (`Control`) follows the modifiers, the modifiers' (`User`) are compared but
    // for their values, and every other section is the same or the change is refused.
    type Sections = Vec<std::sync::Arc<diacraft_doc::Section>>;
    let of = |v: &[&std::sync::Arc<diacraft_doc::Section>], names: &[&str], keep: bool| -> Sections {
        v.iter().copied().filter(|s| names.contains(&s.name.as_str()) == keep).cloned().collect()
    };
    let same_all = |a: &Sections, b: &Sections, steps: &mut u64| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| section_same(x, y, steps));
    let special = SPECIAL_SECTIONS;
    let mut delta = Tier2Delta::default();
    let (oa, ob) = (of(&ka, &special, false), of(&kb, &special, false));
    if !same_all(&oa, &ob, steps) {
        section_delta_into(&oa, &ob, &mut delta, steps);
    }
    // The title and the description, in the form the files hold, are the file's own markup (`svg:title`, `svg:desc`): they are no tier 2, and an edit of one is written as its element.
    let (ua, ub) = (of(&ka, &["User"], true), of(&kb, &["User"], true));
    let (fa, fb) = (super::alt::without_standard_rows(&ua), super::alt::without_standard_rows(&ub));
        section_delta_into(&ua, &ub, &mut delta, steps);
    }
    let (ta, tb) = (of(&ka, &["Character", "Paragraph"], true), of(&kb, &["Character", "Paragraph"], true));
    if text_rows_ride(new, steps) && !same_all(&ta, &tb, steps) {
        section_delta_into(&ta, &tb, &mut delta, steps);
    }
    let (ca, cb) = (of(&ka, &[crate::sections::CONTROL], true), of(&kb, &[crate::sections::CONTROL], true));
    if !same_all(&ca, &cb, steps) && modifiers.is_empty() {
        section_delta_into(&ca, &cb, &mut delta, steps);
    }
    let (ga, gb) = (of(&ka, &["Geometry"], true), of(&kb, &["Geometry"], true));
    let outline = !same_all(&ga, &gb, steps);
    let mut edit = StyleEdit::default();
            continue;
        }
            && cell_same(a, b)
            && !inherited_style_moved(name.as_str(), a, b)
        {
            continue;
            continue;
            carry(&mut delta, name, now);
            continue;
        if let Some(c) = now.filter(|c| super::stylemap::is_custom_end(cell, c)) {
            carry(&mut delta, name, Some(c));
            edit.changes.push((cell, Some(CellVal::stand_in())));
            continue;
            carry(&mut delta, name, Some(c));
            continue;
            Err(_) => carry(&mut delta, name, now),
        }
    }
                    carry(&mut delta, &diacraft_doc::CellName::new(cell), margin);
    fx_before(old, new, &mut edit, &mut delta);
        let failed = edit.changes.iter().find(|(cell, value)| ops_for(cell, value.as_ref(), &edit).is_err()).map(|(cell, _)| *cell);
        } else if super::stylemap::ARROW_CELLS.contains(&bad) {
            &super::stylemap::ARROW_CELLS
            carry(&mut delta, &diacraft_doc::CellName::new(name), new.cells.get(name));
        }
    }
    // The inherited style cells that are written as attributes: the ones no attribute could say were taken out of the edit above, and are carried alone.
    delta.inherited_written = edit
        .changes
        .collect();
    let geo = (outline || !modifiers.is_empty()).then(|| GeoEdit { sheet: std::sync::Arc::clone(new_sheet), outline, modifiers });
    if !delta.sections.is_empty() {
        // Two sections of one name cannot be told apart in the file.
        let mut keys = std::collections::HashSet::new();
        if !new.sections.iter().all(|s| keys.insert((s.name.as_str(), s.ix))) {
    }
/// The work is linear in the sections of the two (the security review): those of `a` are indexed by their keys once, those of `b` are looked up in the
/// say. The retext then writes the values ([`super::runs::Rows::of_values`]), and a row that no character uses is no loss.
/// Sets [`StyleEdit::fill_kind`] for an edit that sets a fill colour or turns a gradient off and says nothing of `FillPattern`: `solid` when the model's fill
pub(crate) fn decide_fill(edit: &mut super::stylemap::StyleEdit, new: &Sheet, mut resolved: impl FnMut(&str) -> Option<f64>) {
/// Sets [`StyleEdit::line`] for an edit that changes a line-end cell, the line's weight, its pattern or its cap: the numbers of the six cells a line end's attributes and a dash's form are
/// worked out from, each the new sheet's own or, where it holds none, what `resolved` says its line style gives it (`None`: nothing does, and the number is left out).
pub(crate) fn decide_line_end(edit: &mut super::stylemap::StyleEdit, new: &Sheet, mut resolved: impl FnMut(&str) -> Option<f64>) {
    use super::stylemap::{ARROW_CELLS, LINE_END_CELLS};
// As `SheetChange`: made for one shape at a time and given up the same turn.
#[allow(clippy::large_enum_variant)]
        style: Option<super::stylemap::StyleEdit>,
        text: Option<super::text::TextEdit>,
        alt: Option<super::alt::AltEdit>,
        match super::text::text_edit(old, new, palette, steps, room) {
            Ok(edit) => edit,
            Err(words) if words == super::text::MEMORY_WORDS => return ShapeChange::Memory,
    let alt = if new.children.is_empty() { super::alt::edit_of(&old.sheet, &new.sheet) } else { None };
mod section_agrees;
#[cfg(test)]
mod stamp_agrees;

#[cfg(test)]
mod tests {
    fn sheet(cells: &[(&str, f64)]) -> Sheet {
    fn modifiers(n: usize, changed: Option<usize>) -> Sheet {
        // Security finding (MEDIUM): a search of the `User` rows for each modifier by a name made for it was quadratic in the rows and charged
        let started = std::time::Instant::now();
        assert!(started.elapsed() < std::time::Duration::from_secs(2), "{:?}", started.elapsed());
                row.cells
                    .insert(diacraft_doc::CellName::new("Value"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_number(value).unwrap()));
        refused(
            sheet_of(rows(&|_| {}), &|s| s.passthrough.push(0, diacraft_doc::RawNode::Text(std::sync::Arc::from("x")))),
            "the section's elements",
        );
    /// The review of the public 0.2.4 pull request: a `User` section that holds a standard title row and nothing else is the file's own markup and carries
    /// nothing, but one that also holds attributes or kept elements carries those: a change of them was no change (both lists of the rows that are not standard came out empty), and a
    /// save dropped it.
            shape_change(old, new, false, &crate::write::runs::no_palette, &mut 0, &mut crate::write::runs::all_the_room())
    fn colour_edit(names: &[(&'static str, &str)]) -> super::super::stylemap::StyleEdit {
        let value = |v: &str| super::super::stylemap::CellVal { text: v.to_owned(), number: v.parse().ok(), unit: None };
        super::super::stylemap::StyleEdit {
        match shape_change(&old, &new, false, &crate::write::runs::no_palette, &mut 0, &mut crate::write::runs::all_the_room()) {
        match shape_change(&old, &new, false, &crate::write::runs::no_palette, &mut 0, &mut crate::write::runs::all_the_room()) {
                matches!(shape_change(&old, &new, false, &crate::write::runs::no_palette, &mut 0, &mut crate::write::runs::all_the_room()), ShapeChange::Refuse(words) if words == WORDS_FRAME_TEXT),
            shape_change(&frame, &frame.clone(), false, &crate::write::runs::no_palette, &mut 0, &mut crate::write::runs::all_the_room()),
}
