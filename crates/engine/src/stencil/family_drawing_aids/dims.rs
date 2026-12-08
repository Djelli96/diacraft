//! **The dimensions that measure themselves** (S-R7): Dimensioning - Engineering's 26 masters and Dimensioning -
//! Architectural's own two.
//!
//! * Our rule, on S-R7: a dimension's text is a field of a `User` row the shape computes from its own cells: the distance between its ends (along x for a horizontal one,
//!   along y for a vertical one, along the line for the others), its radius, its diameter or its angle. Moving an end or resizing the shape works it out again in the same edit, so the
//!   label follows the length and the drawing scale (the cells are in drawing units).
//! * Our rule: the Units row picks the unit; its first item, *Use Drawing Page's Units*, takes the page's default where Set As Page Default wrote one, and the page's drawing
//!   unit where none is written (a foot page shows feet with decimal inches, `12ft 0.00in`). The Precision row is the number picture (`0.00`), and Units Display adds the unit's mark.
//!   Precision & Units... opens those three rows (the Shape Data card), which leaves the text as it was when they are accepted unchanged.
//! * Our rule, on S-R7: Set As Page Default writes the shape's unit, precision and unit display into `User` rows of the page sheet of DiaCraft's own, one set for
//!   each stencil (`DimEng*` for Dimensioning - Engineering, `DimArch*` for Dimensioning - Architectural: the reference keeps them apart); Revert To Page Default writes the page's
//!   precision and unit display back into the shape's rows and never its Units row (one that takes the page's units follows the page's default by itself). A dimension with a unit of its
//!   own that is not the page's keeps every row, and so its text, through Revert.
//! * The architectural Room measure shows millimetres until the page holds a default (`2400.00mm X 2400.00mm` at 1:48), and the page's default after Set As Page
//!   Default (`12ft 0.00in X 9ft 0.00in` on the US Floor Plan), which Revert To Page Default keeps. The US engineering Room measure shows feet and inches (`8'-0" X 8'-0"`), which its
//!   explicit Units keeps through both actions. These texts are the named masters' on those pages; what other masters and other pages show is DiaCraft's rule above, graded unknown.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef, Value};

use super::build::{Figure, formula, number};
use super::looks;
use super::spec::Extra;
use crate::draw::actions::Handler;
use crate::draw::{Problem, Reader, settle_pages};
use crate::stencil::dress::FieldText;
use crate::stencil::family_general::figure::{E, Facts, Path, Z, f, h, mm, w};
use crate::stencil::{MasterSpec, Units, stencil_of_guid};

/// The items of the Units row, in order (M10); the index of an item is the unit the text formulas read.
pub(super) const UNITS: &str =
    "Use Drawing Page's Units;Feet-Inch (1'-0\");Feet (1.00');Inches;Feet (1.00ft);Miles;Millimeters;Centimeters;Meters;Kilometers";

/// The unit DiaCraft adds for a foot page's own units: feet with decimal inches.
const FEET_DECIMAL_INCHES: u8 = 10;

/// A dimension's one field: the length it measures.
pub(super) const LENGTH: [FieldText; 1] = [FieldText { formula: "User.LengthText", shown: "", char_row: 0, line_after: false }];
/// A radius: the mark R before the length.
pub(super) const RADIUS: [FieldText; 1] = [FieldText { formula: "\"R\"&User.LengthText", shown: "", char_row: 0, line_after: false }];
/// A diameter: its sign row, then the length.
pub(super) const DIAMETER: [FieldText; 2] = [
    FieldText { formula: "Prop.DiamSym", shown: "", char_row: 0, line_after: false },
    FieldText { formula: "User.LengthText", shown: "", char_row: 0, line_after: false },
];
/// An angle: its degrees.
pub(super) const ANGLE: [FieldText; 1] = [FieldText { formula: "User.AngleText", shown: "", char_row: 0, line_after: false }];
/// A Room measure: its label row on the first line, its width by its height on the second.
pub(super) const ROOM: [FieldText; 2] = [
    FieldText { formula: "Prop.Shp_text", shown: "Room :", char_row: 0, line_after: true },
    FieldText { formula: "User.WidthText&\" X \"&User.HeightText", shown: "", char_row: 0, line_after: false },
];

/// What a dimension measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Measure {
    /// The distance between its ends along the page's x axis.
    Horizontal,
    /// Along the page's y axis.
    Vertical,
    /// Along its line.
    Along,
    /// The angle between its line and its handle's leg.
    Angle,
    /// A box's width and height (Room measure).
    Room,
    /// Nothing (Centerline, Special characters).
    None,
}

fn measure_of(id: &str) -> Measure {
    let short = id.split('.').nth(1).unwrap_or("");
    match short {
        "room-measure" => Measure::Room,
        "centerline" | "special-characters" => Measure::None,
        _ if short.starts_with("angle") => Measure::Angle,
        _ if short.starts_with("horizontal") || short.starts_with("ordinate-horizontal") || short == "ordinate-multi-horizontal" => {
            Measure::Horizontal
        }
        _ if short.starts_with("vertical") || short.starts_with("ordinate-vertical") || short == "ordinate-multi-vertical" => Measure::Vertical,
        _ => Measure::Along,
    }
}

/// The page rows of a stencil's defaults.
fn page_prefix(id: &str) -> &'static str {
    if id.starts_with("dimensioning-architectural.") { "DimArch" } else { "DimEng" }
}

/// The index of the page's drawing unit in the list of [`UNITS`] (a foot page's is [`FEET_DECIMAL_INCHES`]), -1 for a unit the list lacks: the formula reads the mark the page's
/// `DrawingScale` prints in its own unit (`1 mm.`, `1 ft.`).
const DRAWING_UNIT: &str = "IFERROR(LOOKUP(MID(FORMAT(ThePage!DrawingScale,\"0 u\"),FIND(\" \",FORMAT(ThePage!DrawingScale,\"0 u\"))+1,16),\
\"_;_;_;in.;_;mi.;mm.;cm.;m.;km.;ft.\"),-1)";

/// The text of the length `l` (a number of inches with no unit, a formula) in the unit `User.Unit`, at the picture of the Precision row, with the unit's mark where Units Display shows it.
pub(super) fn length_text(l: &str, picture: &str) -> String {
    let n = format!("ABS({l})");
    let whole = format!("ROUND({n},0)");
    let feet_inch = format!("INT({whole}/12)&\"'-\"&({whole}-INT({whole}/12)*12)&\"\"\"\"");
    let feet_decimal = format!("INT({n}/12)&IF(User.ShowUnit,\"ft \",\" \")&FORMAT({n}-INT({n}/12)*12,{picture})&IF(User.ShowUnit,\"in\",\"\")");
    let factor = "IF(User.Unit=2,1/12,IF(User.Unit=3,1,IF(User.Unit=4,1/12,IF(User.Unit=5,1/63360,IF(User.Unit=6,25.4,IF(User.Unit=7,2.54,\
IF(User.Unit=8,0.0254,IF(User.Unit=9,0.0000254,1))))))))";
    let mark = "IF(User.Unit=2,\"'\",IF(User.Unit=3,\"\"\"\",IF(User.Unit=4,\"ft\",IF(User.Unit=5,\"mi\",IF(User.Unit=6,\"mm\",IF(User.Unit=7,\"cm\",\
IF(User.Unit=8,\"m\",IF(User.Unit=9,\"km\",\"\"))))))))";
    let plain = format!("FORMAT({n}*{factor},{picture})&IF(User.ShowUnit,{mark},\"\")");
    format!("IF(User.Unit=1,{feet_inch},IF(User.Unit={FEET_DECIMAL_INCHES},{feet_decimal},{plain}))")
}

/// The `User` rows of a dimension.
fn user_rows(spec: &MasterSpec, fig: &mut Figure) {
    let measure = measure_of(spec.id);
    if measure == Measure::None {
        return;
    }
    let prefix = page_prefix(spec.id);
    // The architectural Room measure shows millimetres while the page holds no default of its stencil.
    let fallback = if spec.id == "dimensioning-architectural.room-measure" { "6" } else { "IF(User.DrawingUnit<0,3,User.DrawingUnit)" };
    let rows: Vec<(&'static str, String)> = vec![
        ("DrawingUnit", DRAWING_UNIT.to_owned()),
        ("UnitIndex", format!("LOOKUP(Prop.Units,\"{}\")", UNITS.replace('"', "\"\""))),
        ("PageUnit", format!("IFERROR(ThePage!User.{prefix}Units,{fallback})")),
        ("Unit", "IF(User.UnitIndex>0,User.UnitIndex,User.PageUnit)".to_owned()),
        ("ShowUnit", "IF(STRSAME(Prop.UnitsDisplay,\"Show Units\"),1,0)".to_owned()),
    ];
    for (name, text) in rows {
        fig.pen.user(name, crate::stencil::family_general::figure::UserValue::Number(f(text)));
    }
    let lengths: Vec<(&'static str, String)> = match measure {
        Measure::Horizontal => vec![("Length", "ABS(EndX-BeginX)/(1 in)".to_owned())],
        Measure::Vertical => vec![("Length", "ABS(EndY-BeginY)/(1 in)".to_owned())],
        Measure::Along => vec![("Length", "Width/(1 in)".to_owned())],
        Measure::Angle => vec![("AngleValue", "ABS(ANG360(ATAN2(Controls.Row_1.Y-Height*0.5,Controls.Row_1))*180/PI())".to_owned())],
        Measure::Room => vec![("WidthLength", "Width/(1 in)".to_owned()), ("HeightLength", "Height/(1 in)".to_owned())],
        Measure::None => Vec::new(),
    };
    for (name, text) in lengths {
        fig.pen.user(name, crate::stencil::family_general::figure::UserValue::Number(f(text)));
    }
    match measure {
        Measure::Room => {
            fig.pen
                .user("WidthText", crate::stencil::family_general::figure::UserValue::Number(f(length_text("User.WidthLength", "Prop.Precision"))));
            fig.pen
                .user("HeightText", crate::stencil::family_general::figure::UserValue::Number(f(length_text("User.HeightLength", "Prop.Precision"))));
        }
        Measure::Angle => {
            fig.pen.user("AngleText", crate::stencil::family_general::figure::UserValue::Number(f("FORMAT(User.AngleValue,Prop.Precision)&\"°\"")));
        }
        _ => {
            fig.pen.user("LengthText", crate::stencil::family_general::figure::UserValue::Number(f(length_text("User.Length", "Prop.Precision"))));
        }
    }
}

/// Draws a dimension (M18 of each master): its extension lines, its dimension line with arrowheads, and its text; and gives it the rows that measure it.
pub(super) fn draw(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, units: Units, fig: &mut Figure) {
    user_rows(spec, fig);
    // The US engineering Room measure shows feet and inches (its Precision & Units card reads feet-inch units and Show Units).
    if spec.id == "dimensioning-engineering.room-measure" && units == Units::Us {
        fig.props.push(("Units", "Feet-Inch (1'-0\")"));
    }
    let short = spec.id.split('.').nth(1).unwrap_or("");
    match measure_of(spec.id) {
        Measure::Room => {
            fig.pen.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).open());
        }
        Measure::None if short == "centerline" => {
            // The handles stand 10 mm down and left and up and right of the centre (M8: (-0.3937, -0.3937) and (0.3937, 0.3937) in), as fixed lengths.
            fig.pen.handle_at(0, f(format!("-{}", mm(10.0))), f(format!("-{}", mm(10.0))));
            fig.pen.handle_at(1, f(mm(10.0)), f(mm(10.0)));
            // Two crossing centre lines between the handles (M18).
            fig.pen.path(Path::from(f("Controls.Row_1"), h(0.0)).line(f("Controls.Row_2"), h(0.0)).open());
            fig.pen.path(Path::from(w(0.0), f("Controls.Row_1.Y")).line(w(0.0), f("Controls.Row_2.Y")).open());
        }
        Measure::None => {}
        _ if facts.one_d() => looks::dimension_line(fig),
        _ => {}
    }
    let _ = (Z, E::N(0.0));
}

fn missing(id: u32, page: u32) -> Problem {
    Problem::bad(format!("shape {id} is not on page {page}"))
}

/// Where shape `id` of `page` is, and the stencil of its master.
fn read(doc: &Document, page: u32, id: u32) -> Result<(ShapeRef, Option<&'static str>), Problem> {
    let at = doc.find_shape(Owner::Page(page), id).ok_or_else(|| missing(id, page))?;
    let stencil = doc
        .shape(&at)
        .and_then(|s| s.master)
        .and_then(|m| doc.master(m))
        .and_then(|m| m.raw.get("BaseID").or(m.unique_id.as_deref()).and_then(stencil_of_guid));
    Ok((at, stencil))
}

/// The value of a cell of a sheet, as it is held or inherited.
fn held<'a>(doc: &'a Document, sheet: &SheetRef, addr: &CellAddr) -> Option<&'a Value> {
    Resolver::new(doc).resolve(sheet, addr)?.value.cell?.value.as_ref()
}

fn prop_text(doc: &Document, sheet: &SheetRef, row: &str) -> String {
    held(doc, sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Value")).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn user_number(doc: &Document, sheet: &SheetRef, row: &str) -> f64 {
    Reader::new(doc).addr_number(sheet, &CellAddr::in_row("User", None, RowKey::name(row), "Value"))
}

/// The page rows a shape of `stencil` reads.
fn prefix_of(stencil: Option<&str>) -> &'static str {
    if stencil == Some("dimensioning-architectural") { "DimArch" } else { "DimEng" }
}

/// Set As Page Default: the shape's unit, precision and unit display become the page's for its stencil.
fn set_page_default(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let (at, stencil) = read(doc, page, id)?;
    let sheet = SheetRef::Shape(at);
    let prefix = prefix_of(stencil);
    let chosen = user_number(doc, &sheet, "UnitIndex");
    // The page's own unit where the shape takes it: its drawing unit, as the shape reads it.
    let unit = if chosen > 0.0 { chosen } else { page_drawing_unit(doc, page) };
    let precision = prop_text(doc, &sheet, "Precision");
    let show = user_number(doc, &sheet, "ShowUnit");
    let before = doc.clone();
    let slot = doc.pages.iter().position(|p| p.id == page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let target = doc.pages.get_mut(slot).ok_or_else(|| Problem::failed("the page went away"))?;
    let sheet = Arc::make_mut(&mut Arc::make_mut(target).sheet);
    for (row, cell) in
        [("Units", number(unit)), ("Precision", Cell::constant(Value::from_text(&precision)).with_unit("STR")), ("ShowUnits", number(show))]
    {
        sheet
            .set_cell(&CellAddr::in_row("User", None, RowKey::name(&format!("{prefix}{row}")), "Value"), cell)
            .map_err(|e| Problem::failed(e.to_string()))?;
    }
    settle_pages(doc, &before)?;
    super::refresh_page(doc, page);
    Ok(())
}

/// The index of the drawing unit of `page` in the list of [`UNITS`].
fn page_drawing_unit(doc: &Document, page: u32) -> f64 {
    let unit =
        doc.page(page).and_then(|p| p.sheet.cell("DrawingScale").and_then(|c| c.unit.as_deref().map(str::to_ascii_uppercase))).unwrap_or_default();
    match unit.as_str() {
        "FT" | "F_I" => f64::from(FEET_DECIMAL_INCHES),
        "MI" => 5.0,
        "MM" => 6.0,
        "CM" => 7.0,
        "M" => 8.0,
        "KM" => 9.0,
        _ => 3.0,
    }
}

/// Revert To Page Default: the page's precision and unit display become the shape's, unless its Units names a unit of its own that is not the page's default: that
/// dimension keeps its rows. The Units row is never written.
fn revert_to_page_default(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let (at, stencil) = read(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let prefix = prefix_of(stencil);
    let Some(page_sheet) = doc.page(page).map(|p| SheetRef::Page(p.id)) else { return Err(Problem::bad(format!("there is no page {page}"))) };
    let reader = Reader::new(doc);
    let row = |name: &str| CellAddr::in_row("User", None, RowKey::name(&format!("{prefix}{name}")), "Value");
    if !reader.is_set(&page_sheet, &row("Units")) {
        // No default of the stencil on the page: nothing to take.
        return Ok(());
    }
    let unit = reader.addr_number(&page_sheet, &row("Units"));
    let precision = held(doc, &page_sheet, &row("Precision")).map(|v| v.text().to_owned()).unwrap_or_else(|| "0.00".to_owned());
    let show = reader.addr_number(&page_sheet, &row("ShowUnits"));
    let items: Vec<&str> = UNITS.split(';').collect();
    let unit_item = items.get(unit as usize).filter(|_| unit >= 1.0 && unit < items.len() as f64).copied().unwrap_or(items[0]);
    let own_units = prop_text(doc, &sheet, "Units");
    if !own_units.is_empty() && own_units != items[0] && own_units != unit_item {
        // An explicit unit of its own: its text stays as it is.
        return Ok(());
    }
    let writes = [("Precision", precision), ("UnitsDisplay", if show > 0.0 { "Show Units".to_owned() } else { "Don't Show Units".to_owned() })];
    let before = doc.clone();
    let mut changed = false;
    let now: Vec<String> = writes.iter().map(|(name, _)| prop_text(doc, &sheet, name)).collect();
    {
        let shape = crate::draw::shape_mut(doc, page, &at.path).ok_or_else(|| missing(id, page))?;
        for ((name, text), was) in writes.into_iter().zip(now) {
            let addr = CellAddr::in_row("Property", None, RowKey::name(name), "Value");
            let same = was == text;
            if !same {
                Arc::make_mut(&mut shape.sheet)
                    .set_cell(&addr, Cell::constant(Value::from_text(&text)).with_unit("STR"))
                    .map_err(|e| Problem::failed(e.to_string()))?;
                changed = true;
            }
        }
    }
    if changed {
        settle_pages(doc, &before)?;
        super::refresh_page(doc, page);
    }
    Ok(())
}

/// Reset Text Position: the text handle back to its place over the middle of the dimension line.
fn reset_text_position(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let (at, _) = read(doc, page, id)?;
    let before = doc.clone();
    {
        let shape = crate::draw::shape_mut(doc, page, &at.path).ok_or_else(|| missing(id, page))?;
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (cell, text) in [("X", "Width*0.5"), ("Y", "Controls.Row_1.Y")] {
            sheet
                .set_cell(&CellAddr::in_row("Control", None, RowKey::name("Row_2"), cell), formula(text).with_unit("IN"))
                .map_err(|e| Problem::failed(e.to_string()))?;
        }
    }
    settle_pages(doc, &before)
}

pub(super) const SET_PAGE_DEFAULT: Handler = Handler { word: "set_as_page_default", run: set_page_default };
pub(super) const REVERT_TO_PAGE_DEFAULT: Handler = Handler { word: "revert_to_page_default", run: revert_to_page_default };
pub(super) const RESET_TEXT_POSITION: Handler = Handler { word: "reset_text_position", run: reset_text_position };
