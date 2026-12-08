//! Connections worked out from glue formulas (the rules are ours).
//!
//! **What a glue formula is**. A shape whose cells place it on a Connection row of another shape is connected to that shape, whether or not the page holds a
//! `Connect` element for the pair. Three forms name one target shape `T` and one of its Connection rows `k` (counted from 1, as formulas count them):
//!
//! * **(a) a 1-D end:** `BeginX` and `BeginY`, or `EndX` and `EndY`, are both `PAR(PNT(Sheet.T!Connections.Xk, Sheet.T!Connections.Yk))`. One record for each end glued so.
//! * **(b) a pin and an angle:** `PinX` and `PinY` are `LOCTOPAR(PNT(Sheet.T!Connections.Xk, Sheet.T!Connections.Yk), Sheet.T!…, …)` and `Angle` is
//!   `ANGLETOPAR(…, Sheet.T!…, …)`. Two records: the pin's and the angle's.
//! * **(c) a pin with an offset:** `PinX` is `PNTX` and `PinY` is `PNTY` of such a `LOCTOPAR(PNT(…))`, each plus or minus a length, and `Angle` is not tied to `T`. One record.
//!
//! A pin whose two cells name the same row of the same target is glued (forms (b) and (c) alike, and a bare `LOCTOPAR` pin with a free angle is (c)'s one record); its angle adds
//! the second record only when it is an `ANGLETOPAR` read in `T`'s frame. The forms are matched on the parsed tree the cell holds, never on its text.
//!
//! **What DiaCraft does with them**. When a page is opened, [`derive_document`] adds to the page's [`Connects`] a record with
//! [`Connect::derived`] set for each glue of these forms that no `Connect` of the page already records for the same shape and cell (`BeginX` and `BeginY` are one end,
//! `EndX` and `EndY` the other, `PinX` and `PinY` the pin; a record with no `FromCell` says which by its `FromPart`). The records are what give a 1-D end: `FromCell` `BeginX` (`FromPart` 9) or `EndX`
//! (12), `ToCell` `Connections.Xk`, `ToPart` 100 + k − 1; a pin's is `FromCell` `PinX` (`FromPart` 14, the pin) and an angle's `FromCell` `Angle` (`FromPart` 13), each with the same
//! `ToCell` and `ToPart` (the spec's Q2 leaves these open: they are ours until it is settled). Everything that reads a page's connections then reads them as it reads the file's.
//!
//! **What is never written**: no writer stores a derived record ([`Connects::written`]). A VSDX save leaves it out, as the reference application's own
//! saves do, and a `.diacraft` save keeps the formulas, from which the next open derives it again.
//!
//! **What makes no record**: a target that is not a shape of the page, the shape itself, a row the target does not have (its own, its master's or a style's),
//! two cells of one end or of the pin that name different targets or rows, a cell whose formula is inherited (a member of a master formula names the master's shapes), and any
//! other formula. No warning is given, and the cells keep what the file holds.
//!
//! **Cost.** One walk of each page's shapes, with no recursion. A cell is looked at only when its formula is local and parsed; the match walks a few nodes of it. The rows of
//! a target are read once per target, and only up to [`MAX_TARGET_ROWS`].

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_formula::{BinaryOp, Call, CellRef, Expr, Qualifier};

use crate::cell::FormulaSlot;
use crate::document::Document;
use crate::part::{Connect, Connects, Page};
use crate::resolve::Resolver;
use crate::shape::Shape;
use crate::sheet::{RowKey, SectionKey};
use crate::sheet_ref::{Owner, ShapeRef, SheetRef};

/// `FromPart` of a 1-D shape's begin point.
pub const FROM_BEGIN: u32 = 9;
/// `FromPart` of a 1-D shape's end point.
pub const FROM_END: u32 = 12;
/// `FromPart` of a shape's angle.
pub const FROM_ANGLE: u32 = 13;
/// `FromPart` of a shape's pin.
pub const FROM_PIN: u32 = 14;
/// `ToPart` of a target's first Connection row: the row with `IX` `n` is 100 + `n`.
pub const TO_CONNECTION_BASE: u32 = 100;

/// The most rows of a target's `Connection` section that are read to know whether it has the row a glue names (counted over the shape, its master and its styles before they
/// are merged). A target with more makes no record: a glue to it is left as the file has it.
pub const MAX_TARGET_ROWS: usize = 4_096;

/// The most `+` and `-` terms an offset pin may add before its `PNTX` or `PNTY` (form (c)): a pin of more is no glue of the forms.
const MAX_OFFSET_TERMS: usize = 8;

/// Which cells of a shape a record is for: one end of a 1-D shape, the pin, or the angle. A file's `Connect` row for one of them stops a record being derived for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Glued {
    Begin,
    End,
    Pin,
    Angle,
}

impl Glued {
    /// What a `FromCell` names, or `None` for a cell no derived record is made for (a control handle's, a guide's alignment).
    fn of_cell(cell: &str) -> Option<Glued> {
        match cell {
            "BeginX" | "BeginY" => Some(Glued::Begin),
            "EndX" | "EndY" => Some(Glued::End),
            "PinX" | "PinY" => Some(Glued::Pin),
            "Angle" => Some(Glued::Angle),
            _ => None,
        }
    }

    /// What a `FromPart` names, for a record with no `FromCell`: the begin point or either of its coordinates (9, 7, 8), the end point or either
    /// of its coordinates (12, 10, 11), the angle (13) and the pin (14). `None` for any other part.
    fn of_part(part: u32) -> Option<Glued> {
        match part {
            FROM_BEGIN | 7 | 8 => Some(Glued::Begin),
            FROM_END | 10 | 11 => Some(Glued::End),
            FROM_ANGLE => Some(Glued::Angle),
            FROM_PIN => Some(Glued::Pin),
            _ => None,
        }
    }

    /// What a record of the file is for: its `FromCell` says, and its `FromPart` where it has no `FromCell`.
    fn of_record(connect: &Connect) -> Option<Glued> {
        match connect.from_cell.as_deref() {
            Some(cell) => Glued::of_cell(cell),
            None => Glued::of_part(connect.from_part?),
        }
    }

    fn cell_name(self) -> &'static str {
        match self {
            Glued::Begin => "BeginX",
            Glued::End => "EndX",
            Glued::Pin => "PinX",
            Glued::Angle => "Angle",
        }
    }

    fn part_code(self) -> u32 {
        match self {
            Glued::Begin => FROM_BEGIN,
            Glued::End => FROM_END,
            Glued::Pin => FROM_PIN,
            Glued::Angle => FROM_ANGLE,
        }
    }
}

/// A glue a formula names: the target shape's `ID` and the Connection row, counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Target {
    shape: u32,
    row: u32,
}

/// Adds the derived records of every page of `doc` and says how many it added: [`derived_by_page`], then [`put_derived`].
pub fn derive_document(doc: &mut Document) -> usize {
    let found = derived_by_page(doc);
    put_derived(doc, found)
}

/// The derived records of each page of `doc` that has some or held some before, by the page's place in [`Document::pages`]: what [`put_derived`] puts in. A reader that keeps a
/// budget charges them between the two.
pub fn derived_by_page(doc: &Document) -> Vec<(usize, Vec<Connect>)> {
    let res = Resolver::new(doc);
    let mut found = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        let records = derive_page(&res, page);
        if !records.is_empty() || page.connects.has_derived() {
            found.push((at, records));
        }
    }
    found
}

/// Makes the derived records of each page listed what `found` says: the page's own records stay, in their order, and the derived ones follow them, the ones it held before
/// dropped (so working a page out twice adds nothing). Says how many records it put in.
pub fn put_derived(doc: &mut Document, found: Vec<(usize, Vec<Connect>)>) -> usize {
    let mut added = 0usize;
    for (at, records) in found {
        let Some(page) = doc.pages.get_mut(at) else { continue };
        let page = Arc::make_mut(page);
        added = added.saturating_add(records.len());
        let list: Vec<Connect> = page.connects.iter().filter(|c| !c.derived).cloned().chain(records).collect();
        page.connects = Connects::from_vec(list);
    }
    added
}

/// The derived records of one page, in the order of its shapes (a parent before its members), each shape's begin, end, pin and angle in that order. The page's own records
/// (those not derived) say which cells already have one.
pub fn derive_page(res: &Resolver<'_>, page: &Page) -> Vec<Connect> {
    derive_page_within(res, page, usize::MAX)
}

/// [`derive_page`], stopping once `most` records are made: what a reader that keeps a budget asks, so that it makes no more of them than it can pay for and one.
pub fn derive_page_within(res: &Resolver<'_>, page: &Page, most: usize) -> Vec<Connect> {
    let refs = shape_refs(page);
    let recorded: HashSet<(u32, Glued)> =
        page.connects.iter().filter(|c| !c.derived).filter_map(|c| Some((c.from_sheet, Glued::of_record(c)?))).collect();
    let mut rows = TargetRows { res, refs: &refs, known: HashMap::new() };
    let mut out = Vec::new();
    let mut stack: Vec<&Arc<Shape>> = page.shapes.iter().rev().collect();
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().rev());
        for (glued, target) in glues_of(shape) {
            if out.len() >= most {
                return out;
            }
            if target.shape == shape.id || recorded.contains(&(shape.id, glued)) || !rows.has(target) {
                continue;
            }
            out.push(record(shape.id, glued, target));
        }
    }
    out
}

/// The record of one glue.
fn record(from: u32, glued: Glued, target: Target) -> Connect {
    Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(glued.cell_name())),
        from_part: Some(glued.part_code()),
        to_sheet: target.shape,
        to_cell: Some(Arc::from(format!("Connections.X{}", target.row))),
        to_part: Some(TO_CONNECTION_BASE.saturating_add(target.row.saturating_sub(1))),
        derived: true,
        ..Connect::default()
    }
}

/// Where each shape of a page is, by `ID` (the first, where a hostile file repeats one), walked with no recursion.
fn shape_refs(page: &Page) -> HashMap<u32, ShapeRef> {
    let owner = Owner::Page(page.id);
    let mut refs = HashMap::new();
    let mut stack: Vec<(ShapeRef, &Arc<Shape>)> = Vec::new();
    for (at, shape) in page.shapes.iter().enumerate().rev() {
        stack.push((ShapeRef::top(owner, u32::try_from(at).unwrap_or(u32::MAX)), shape));
    }
    while let Some((at, shape)) = stack.pop() {
        for (i, child) in shape.children.iter().enumerate().rev() {
            stack.push((at.child(u32::try_from(i).unwrap_or(u32::MAX)), child));
        }
        refs.entry(shape.id).or_insert(at);
    }
    refs
}

/// Whether a target has a Connection row, read once per target.
struct TargetRows<'r, 'a> {
    res: &'r Resolver<'a>,
    refs: &'r HashMap<u32, ShapeRef>,
    /// The rows each target has, counted from 1; `None` for a target that is no shape of the page or has too many rows to read.
    known: HashMap<u32, Option<HashSet<u32>>>,
}

impl TargetRows<'_, '_> {
    fn has(&mut self, target: Target) -> bool {
        let (res, refs) = (self.res, self.refs);
        let rows = self.known.entry(target.shape).or_insert_with(|| {
            let sheet = SheetRef::Shape(refs.get(&target.shape)?.clone());
            let section = SectionKey::new("Connection", None);
            if res.rows_held(&sheet, &section)? > MAX_TARGET_ROWS {
                return None;
            }
            let found = res.effective_row_keys(&sheet, &section)?;
            // A row's number in a formula is its `IX` plus one; a named row has the place it is at (as the engine numbers the points it reads).
            Some(
                found
                    .iter()
                    .enumerate()
                    .map(|(position, row)| match &row.key {
                        RowKey::Ix(ix) => ix.saturating_add(1),
                        RowKey::Name(_) => u32::try_from(position).unwrap_or(u32::MAX).saturating_add(1),
                    })
                    .collect(),
            )
        });
        rows.as_ref().is_some_and(|rows| rows.contains(&target.row))
    }
}

/// The glues a shape's own formulas make, in the order begin, end, pin, angle.
fn glues_of(shape: &Shape) -> Vec<(Glued, Target)> {
    let sheet = &shape.sheet;
    let local = |name: &str| -> Option<&Expr> {
        match &sheet.cell(name)?.formula {
            FormulaSlot::Local(formula) => formula.ast.as_ref().ok(),
            _ => None,
        }
    };
    let mut out = Vec::new();
    for (glued, x, y) in [(Glued::Begin, "BeginX", "BeginY"), (Glued::End, "EndX", "EndY")] {
        if let (Some(fx), Some(fy)) = (local(x), local(y))
            && let (Some(a), Some(b)) = (end_glue(fx), end_glue(fy))
            && a == b
        {
            out.push((glued, a));
        }
    }
    if let (Some(fx), Some(fy)) = (local("PinX"), local("PinY"))
        && let (Some(a), Some(b)) = (pin_glue(fx, "PNTX"), pin_glue(fy, "PNTY"))
        && a == b
    {
        out.push((Glued::Pin, a));
        if local("Angle").is_some_and(|angle| angle_in_frame_of(angle, a.shape)) {
            out.push((Glued::Angle, a));
        }
    }
    out
}

/// Form (a): `PAR(PNT(Sheet.T!Connections.Xk, Sheet.T!Connections.Yk))`.
fn end_glue(expr: &Expr) -> Option<Target> {
    let par = call(expr, "PAR", 1)?;
    point_on_row(par.args.first()?.as_ref()?)
}

/// Forms (b) and (c) for one pin cell: `LOCTOPAR(PNT(...), Sheet.T!..., ...)` as it is, or `pick` (`PNTX` for `PinX`, `PNTY` for `PinY`) of it plus or minus lengths.
fn pin_glue(expr: &Expr, pick: &str) -> Option<Target> {
    let mut at = expr;
    for _ in 0..=MAX_OFFSET_TERMS {
        match at {
            Expr::Binary(BinaryOp::Add | BinaryOp::Sub, left, _) => at = left,
            _ => break,
        }
    }
    let inner = match call(at, pick, 1) {
        Some(picked) => picked.args.first()?.as_ref()?,
        // The offset form must pick the coordinate: a bare `LOCTOPAR` plus a length is no glue of the forms.
        None if std::ptr::eq(at, expr) => at,
        None => return None,
    };
    let loc = call(inner, "LOCTOPAR", 3)?;
    let target = point_on_row(loc.args.first()?.as_ref()?)?;
    // The point is read in the target's frame: the second argument is a cell of `Sheet.T`.
    (sheet_of(loc.args.get(1)?.as_ref()?) == Some(target.shape)).then_some(target)
}

/// Whether an `Angle` formula is `ANGLETOPAR(…, Sheet.T!…, …)`: an angle read in the target's frame (form (b)).
fn angle_in_frame_of(expr: &Expr, target: u32) -> bool {
    call(expr, "ANGLETOPAR", 3).and_then(|c| c.args.get(1)?.as_ref()).and_then(sheet_of) == Some(target)
}

/// `PNT(Sheet.T!Connections.Xk, Sheet.T!Connections.Yk)`: one row of one shape, both coordinates.
fn point_on_row(expr: &Expr) -> Option<Target> {
    let pnt = call(expr, "PNT", 2)?;
    let (x, y) = (row_cell(pnt.args.first()?.as_ref()?)?, row_cell(pnt.args.get(1)?.as_ref()?)?);
    match (x, y) {
        ((tx, 'X', kx), (ty, 'Y', ky)) if tx == ty && kx == ky => Some(Target { shape: tx, row: kx }),
        _ => None,
    }
}

/// `Sheet.T!Connections.Xk` or `Sheet.T!Connections.Yk`: the shape, the letter (in capitals) and the row.
fn row_cell(expr: &Expr) -> Option<(u32, char, u32)> {
    let Expr::Ref(r) = expr else { return None };
    let shape = sheet_id(r)?;
    let [section, cell] = r.path.as_slice() else { return None };
    if section.index.is_some() || cell.index.is_some() || !section.name.eq_ignore_ascii_case("Connections") {
        return None;
    }
    let mut chars = cell.name.chars();
    let letter = chars.next()?.to_ascii_uppercase();
    let digits = chars.as_str();
    if !matches!(letter, 'X' | 'Y') || digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let row: u32 = digits.parse().ok()?;
    (row >= 1).then_some((shape, letter, row))
}

/// The `ID` a reference is qualified by when it is a cell of `Sheet.N`.
fn sheet_of(expr: &Expr) -> Option<u32> {
    match expr {
        Expr::Ref(r) => sheet_id(r),
        _ => None,
    }
}

/// `N` of a reference qualified by `Sheet.N!` alone.
fn sheet_id(r: &CellRef) -> Option<u32> {
    let [Qualifier::Path(segments)] = r.qualifiers.as_slice() else { return None };
    let [word, id] = segments.as_slice() else { return None };
    if word.index.is_some() || id.index.is_some() || !word.name.eq_ignore_ascii_case("Sheet") || !id.name.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    id.name.parse().ok()
}

/// The call `name` (any letter case) with `arity` arguments and no qualifier, as the expression itself.
fn call<'e>(expr: &'e Expr, name: &str, arity: usize) -> Option<&'e Call> {
    match expr {
        Expr::Call(c) if c.is(name) && c.qualifiers.is_empty() && c.args.len() == arity => Some(c),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str) -> Expr {
        diacraft_formula::parse(text).ast.unwrap()
    }

    /// A caller that keeps a budget asks for no more records than it can pay for and one (CodeRabbit s3-05 #2).
    #[test]
    fn a_page_makes_no_more_records_than_it_is_asked_for() {
        use crate::{Cell, CellName, Row, Section, Value};

        let pin = "LOCTOPAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1),Sheet.1!EventXFMod,EventXFMod)";
        let mut target = Shape::new(1);
        let mut section = Section::new("Connection", None);
        section.rows.push(Arc::new(Row { ix: Some(0), ..Row::default() }));
        Arc::make_mut(&mut target.sheet).sections.push(Arc::new(section));
        let mut page = Page::new(0, "Page");
        page.shapes.push(Arc::new(target));
        for id in 2..5 {
            let mut shape = Shape::new(id);
            for name in ["PinX", "PinY"] {
                Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::with_formula(pin, Some(Value::from_text("1"))));
            }
            page.shapes.push(Arc::new(shape));
        }
        let mut doc = Document::new_blank();
        doc.pages = crate::SharedVec::from_vec(vec![Arc::new(page)]);
        let Some(page) = doc.pages.get(0) else { panic!("no page") };
        let res = Resolver::new(&doc);
        for (most, made) in [(0, 0), (2, 2), (3, 3), (usize::MAX, 3)] {
            assert_eq!(derive_page_within(&res, page, most).len(), made, "asked for {most}");
        }
        assert_eq!(derive_page(&res, page).len(), 3);
    }

    #[test]
    fn a_1d_end_names_the_shape_and_the_row() {
        let e = parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.1!Connections.Y3))");
        assert_eq!(end_glue(&e), Some(Target { shape: 1, row: 3 }));
        assert_eq!(end_glue(&parsed("par(pnt(Sheet.12!Connections.X1, Sheet.12!Connections.Y1))")), Some(Target { shape: 12, row: 1 }));
    }

    #[test]
    fn an_end_whose_two_coordinates_name_different_rows_or_shapes_is_no_glue() {
        assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.1!Connections.Y2))")), None);
        assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.2!Connections.Y3))")), None);
        assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.Y3,Sheet.1!Connections.X3))")), None);
        assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X0,Sheet.1!Connections.Y0))")), None);
        assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Width,Sheet.1!Height))")), None);
        assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.1!Connections.Y3))+1 in")), None);
        assert_eq!(end_glue(&parsed("Sheet.1!PinX")), None);
    }

    #[test]
    fn a_pin_glue_is_the_bare_loctopar_or_the_picked_coordinate_with_offsets() {
        let bare = parsed("LOCTOPAR(PNT(Sheet.10!Connections.X2,Sheet.10!Connections.Y2),Sheet.10!EventXFMod,EventXFMod)");
        assert_eq!(pin_glue(&bare, "PNTX"), Some(Target { shape: 10, row: 2 }));
        let offset = parsed("PNTX(LOCTOPAR(PNT(Sheet.10!Connections.X3,Sheet.10!Connections.Y3),Sheet.10!EventXFMod,EventXFMod))+0.5 in");
        assert_eq!(pin_glue(&offset, "PNTX"), Some(Target { shape: 10, row: 3 }));
        assert_eq!(pin_glue(&offset, "PNTY"), None, "PinY picks the y");
        let two = parsed("PNTY(LOCTOPAR(PNT(Sheet.10!Connections.X3,Sheet.10!Connections.Y3),Sheet.10!EventXFMod,EventXFMod))-1 in+2 mm");
        assert_eq!(pin_glue(&two, "PNTY"), Some(Target { shape: 10, row: 3 }));
        let bare_plus = parsed("LOCTOPAR(PNT(Sheet.10!Connections.X2,Sheet.10!Connections.Y2),Sheet.10!EventXFMod,EventXFMod)+1 in");
        assert_eq!(pin_glue(&bare_plus, "PNTX"), None);
        let other_frame = parsed("LOCTOPAR(PNT(Sheet.10!Connections.X2,Sheet.10!Connections.Y2),Sheet.11!EventXFMod,EventXFMod)");
        assert_eq!(pin_glue(&other_frame, "PNTX"), None);
        assert_eq!(pin_glue(&parsed("Sheet.10!PinX+1 in"), "PNTX"), None);
    }

    #[test]
    fn an_angle_is_tied_only_when_it_is_read_in_the_targets_frame() {
        assert!(angle_in_frame_of(&parsed("ANGLETOPAR(0 deg,Sheet.10!EventXFMod,EventXFMod)"), 10));
        assert!(!angle_in_frame_of(&parsed("ANGLETOPAR(0 deg,Sheet.11!EventXFMod,EventXFMod)"), 10));
        assert!(!angle_in_frame_of(&parsed("0 deg"), 10));
    }
}
