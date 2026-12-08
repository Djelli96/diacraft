//! Data graphics: the sixteen data graphic styles of DiaCraft's own, drawn as editable shapes beside the shapes whose data they show (`data_graphic.designs`,
//! `data_graphic.apply`, `data_graphic.remove`, `data_graphic.list`; `docs/editing-commands.md`, "Data graphics"; the recipes are `docs/design/decorative-sets/0.2.6/MANIFEST.md`'s).
//!
//! * Our rule. Sixteen designs in the board order. **Five follow a field**: Estuary Gauge, Ink Reservoir, Tidal Orbit and Harbor Dial draw the number of a field between a
//!   minimum and a maximum, and Sail Tag shows the text of a field. **The other eleven show the values of their boards**, as ordinary shapes a person may change, and read no field: no
//!   threshold, order, count rule or rule for several fields is invented for them.
//! * Our rule. A graphic is one group of the page's top level. The group's `User.DiaCraftDataGraphic` names the design; each member's `User.DiaCraftPart` names its part. Every
//!   length of a member is a share of the group's, so a graphic resizes as a whole and every part stays editable.
//! * Our rule. A graphic stands below the shape it shows, by formulas of that shape (`User.DiaCraftDataHost` names it), so it follows a move, a size, a turn and a group of it.
//!   A graphic moved on its own stays where it is put; a move of it together with its shape is the shape's move.
//! * `documented`, the data bar. A design that draws a number is empty at the minimum and full at the maximum, held between them:
//!   `User.DataFraction` reads the field, `User.DataMin` and `User.DataMax`. The minimum is 0 and the maximum 100 of the field's unit unless given, which is 0% and 100% for a percentage.
//!   A number with no value reads as 0, as a text field of it does.
//! * Our rule. A shape has one graphic: a design applied again takes the place of the one it has. A graphic goes when its shape is deleted or cut and is copied with it.
//! * The shape a graphic shows is never written: no cell, no row, no text.

mod build;
mod recipes;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, Document, FormulaSlot, MAX_SHAPES_PER_PAGE, Owner, RowKey, SectionKey, Shape, ShapeRef, ShapeType, SheetRef, Value,
};

pub use build::UNITS_PER_INCH;

use self::build::{GAP, Graphic, Part, Share, Stand, group, member, stand_formulas, user_formula, user_number, user_text};
use super::decor::Ink;
use super::read::Reader;
use super::remap::sheet_refs;
use super::shapedata::Kind;
use super::shapes::{delete_shapes, page_stats, subtree_ids};
use super::{Problem, fields, page_mut, require_page, units_per_inch, write_cells};

/// The `User` row of a graphic that names its design.
pub const MARK_ROW: &str = "DiaCraftDataGraphic";
/// The `User` row of a graphic that names the shape it shows, by a formula of that shape.
pub const HOST_ROW: &str = "DiaCraftDataHost";
/// The `User` row of a graphic that names the Shape Data row it follows.
pub const FIELD_ROW: &str = "DiaCraftDataField";
/// The `User` rows of the range of a graphic that follows a number, and the share of the range it draws.
pub const MIN_ROW: &str = "DataMin";
pub const MAX_ROW: &str = "DataMax";
pub const SHARE_ROW: &str = "DataFraction";
/// The `User` row of a member that says which part of the design it is.
pub const PART_ROW: &str = "DiaCraftPart";
/// The part that is the field of a design, with nothing drawn.
pub const FIELD_PART: &str = "field";
/// The part of Sail Tag that holds the text.
const TAG_PART: &str = "tag";

/// The most shapes one call applies a design to, or takes it off.
pub const MAX_HOSTS: usize = 256;

/// The room the page of a [`sample`] leaves around the graphic, in units.
const SAMPLE_MARGIN: f64 = 6.0;

/// What a design that follows a field draws of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follows {
    /// The number of the field between a minimum and a maximum.
    Number,
    /// The text of the field.
    Text,
}

impl Follows {
    /// The word the commands say it by.
    pub fn word(self) -> &'static str {
        match self {
            Follows::Number => "min_max",
            Follows::Text => "text",
        }
    }
}

/// One design.
#[derive(Debug)]
pub struct Design {
    /// Its stable id: its name in lower case with dashes.
    pub id: &'static str,
    pub name: &'static str,
    /// The board it was drawn from (`data-01`, `data-02`) and its place on it, counted from 1.
    board: u8,
    row: u8,
    column: u8,
    /// The logical field it is drawn in: width and height in units of 1/96 inch.
    pub size: (f64, f64),
    pub follows: Option<Follows>,
    /// The share a design that draws a number shows in its sample: the value of its board.
    sample: f64,
    /// The inks of its recipe: every fill and line of its shapes is one of them.
    pub inks: &'static [Ink],
    draw: fn(&Share) -> Vec<Part>,
}

impl Design {
    /// The board the design was drawn from.
    pub fn board(&self) -> String {
        format!("data-graphics/data-0{}", self.board)
    }

    /// The design's row and column on the board.
    pub fn place(&self) -> (u8, u8) {
        (self.row, self.column)
    }
}

/// The designs in board order.
pub fn designs() -> &'static [Design] {
    &recipes::DESIGNS
}

/// The design with this id.
pub fn design(id: &str) -> Option<&'static Design> {
    designs().iter().find(|d| d.id == id)
}

/// The number a cell keeps: rounded to nine places as [`crate::stencil::number_text`] writes it, so that a bound is checked as it will be stored. A zero is `0`; a number that is not finite is
/// left so that the range check refuses it.
fn stored(n: f64) -> f64 {
    let rounded = (n * 1.0e9).round() / 1.0e9;
    if rounded.is_finite() && rounded == 0.0 { 0.0 } else { rounded }
}

/// The share of its range a value is: 0 at the minimum and 1 at the maximum, held between them. `None` where there is no range: a number that is not finite, a maximum that is not above the
/// minimum, or a difference that is not finite.
pub fn share_of(value: f64, min: f64, max: f64) -> Option<f64> {
    if !(value.is_finite() && min.is_finite() && max.is_finite()) || max <= min {
        return None;
    }
    let span = max - min;
    if !span.is_finite() {
        return None;
    }
    Some(((value - min) / span).clamp(0.0, 1.0))
}

// ---- what a graphic says ------------------------------------------------------------------------------------------------------

fn user_cell<'a>(shape: &'a Shape, row: &str) -> Option<&'a Cell> {
    shape.sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(row))?.cells.get("Value")
}

fn user_value(shape: &Shape, row: &str) -> Option<String> {
    user_cell(shape, row)?.value.as_ref().map(|v| v.text().to_owned())
}

fn user_amount(shape: &Shape, row: &str) -> Option<f64> {
    user_cell(shape, row)?.value.as_ref().and_then(|v| v.number()).filter(|n| n.is_finite())
}

/// Whether a shape says it is a data graphic. The layouts use it to leave a graphic with its shape.
pub(crate) fn is_graphic(shape: &Shape) -> bool {
    shape.kind == ShapeType::Group && user_value(shape, MARK_ROW).is_some_and(|t| !t.is_empty())
}

/// The shape a graphic shows: the one its `User.DiaCraftDataHost` formula names. `None` for a graphic with no formula (one pasted without its shape). Auto Space reads it to measure a
/// shape together with its graphic.
pub(crate) fn host_of(shape: &Shape) -> Option<u32> {
    let FormulaSlot::Local(formula) = &user_cell(shape, HOST_ROW)?.formula else { return None };
    sheet_refs(&formula.source).first().map(|r| r.2)
}

/// A graphic found on a page.
struct Found<'a> {
    id: u32,
    path: Vec<u32>,
    host: Option<u32>,
    shape: &'a Shape,
}

/// The data graphics of a page, in document order: one walk of it, no further than [`MAX_SHAPES_PER_PAGE`] shapes. A graphic's members are not looked into.
fn graphics_on(doc: &Document, page: u32) -> Result<Vec<Found<'_>>, Problem> {
    let top = &doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.shapes;
    let mut found = Vec::new();
    // The shapes still to look at, the next on top: each with its depth and its place in its list.
    let mut stack: Vec<(usize, u32, &Shape)> = top.iter().enumerate().map(|(i, s)| (0, u32::try_from(i).unwrap_or(u32::MAX), &**s)).collect();
    stack.reverse();
    let mut path: Vec<u32> = Vec::new();
    let mut visits = 0_usize;
    while let Some((depth, index, shape)) = stack.pop() {
        visits += 1;
        if visits > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        path.truncate(depth);
        path.push(index);
        if is_graphic(shape) {
            found.push(Found { id: shape.id, path: path.clone(), host: host_of(shape), shape });
            continue;
        }
        let from = stack.len();
        stack.extend(shape.children.iter().enumerate().map(|(i, c)| (depth + 1, u32::try_from(i).unwrap_or(u32::MAX), &**c)));
        if let Some(tail) = stack.get_mut(from..) {
            tail.reverse();
        }
    }
    Ok(found)
}

/// What an `ID` a command names stands for.
enum Stands {
    /// A graphic, or a member of one: the graphic and the shape it shows.
    Graphic { graphic: u32, host: Option<u32> },
    /// Any other shape.
    Shape(u32),
}

/// What each of `ids` stands for. An `ID` that is not on the page is refused.
fn stand_for(doc: &Document, page: u32, ids: &[u32], graphics: &[Found<'_>]) -> Result<Vec<Stands>, Problem> {
    require_page(doc, page)?;
    let named = super::scan::Named::of(doc, page, ids.iter().copied())?;
    ids.iter()
        .map(|id| {
            let at = named.require(*id)?;
            Ok(match graphics.iter().find(|g| at.path.starts_with(&g.path)) {
                Some(g) => Stands::Graphic { graphic: g.id, host: g.host },
                None => Stands::Shape(*id),
            })
        })
        .collect()
}

/// The shapes a design is applied to: each of `ids`, or the shape a graphic among them shows, each once, in the order named.
fn hosts(doc: &Document, page: u32, ids: &[u32], graphics: &[Found<'_>]) -> Result<Vec<u32>, Problem> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for stands in stand_for(doc, page, ids, graphics)? {
        let host = match stands {
            Stands::Shape(id) => id,
            Stands::Graphic { graphic, host } => {
                host.ok_or_else(|| Problem::bad(format!("shape {graphic} is a data graphic that shows no shape: name the shape")))?
            }
        };
        if seen.insert(host) {
            out.push(host);
        }
    }
    Ok(out)
}

// ---- applying ------------------------------------------------------------------------------------------------------------------

/// What `data_graphic.apply` asks for.
#[derive(Debug)]
pub struct Request<'a> {
    pub design: &'static Design,
    pub ids: &'a [u32],
    /// The Shape Data row a design that follows a field follows.
    pub field: Option<&'a str>,
    /// The ends of the range of a design that draws a number, in the field's unit.
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// The session's high-water mark of shape ids on the page: new ids are above it.
    pub above: u32,
}

/// A graphic that was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Made {
    /// The shape it shows.
    pub shape: u32,
    /// The graphic.
    pub graphic: u32,
}

/// What an application made.
#[derive(Debug, Default)]
pub struct Applied {
    pub made: Vec<Made>,
    /// The highest `ID` given.
    pub highest: u32,
}

/// The data of one shape a design follows.
enum Linked {
    /// The shape's own sample.
    No,
    Number {
        row: String,
        min: f64,
        max: f64,
        share: f64,
    },
    Text {
        row: String,
        format: Option<String>,
        kind: Kind,
    },
}

/// The parameters a design takes: a sample design takes none; one that follows text takes `field`; one that follows a number takes `field`, `min` and `max`.
fn check_request(request: &Request<'_>) -> Result<(), Problem> {
    let design = request.design;
    match design.follows {
        None if request.field.is_some() || request.min.is_some() || request.max.is_some() => {
            Err(Problem::bad(format!("{} shows its sample values and reads no field: it takes no `field`, `min` or `max`", design.id)))
        }
        Some(_) if request.field.is_none() => {
            Err(Problem::bad(format!("{} follows a Shape Data field: give `field`, the row's name (shapedata.list gives them)", design.id)))
        }
        Some(Follows::Text) if request.min.is_some() || request.max.is_some() => {
            Err(Problem::bad(format!("{} follows the text of a field and takes no `min` or `max`", design.id)))
        }
        _ => Ok(()),
    }
}

/// What the design follows of shape `id` at `at`, checked: the field is there, has a number where one is drawn, and the range is a range.
fn linked(doc: &Document, at: &ShapeRef, id: u32, request: &Request<'_>) -> Result<Linked, Problem> {
    let (Some(follows), Some(named)) = (request.design.follows, request.field) else { return Ok(Linked::No) };
    let wanted = named.strip_prefix("Prop.").unwrap_or(named);
    let listed = super::shapedata::read_at(doc, at)?;
    let quoted = |text: &str| crate::error::shown(text);
    let Some(field) = listed.fields.iter().find(|f| f.row.eq_ignore_ascii_case(wanted)) else {
        return Err(Problem::bad(format!("shape {id} has no shape data field {}", quoted(wanted))));
    };
    if !fields::writable(&field.row) {
        return Err(Problem::bad(format!("shape {id}: the row {} has a name no formula can write", quoted(&field.row))));
    }
    let row = field.row.clone();
    if follows == Follows::Text {
        // The field's picture, where it has one, else its kind's (a list's `Format` holds its items, and an empty one is no picture).
        let picture = (!field.kind.is_list() && !field.format.trim().is_empty()).then(|| field.format.clone());
        let format = Some(picture.unwrap_or_else(|| fields::default_format(fields::prop_kind(field.type_code.map(|c| c as f64))).to_owned()));
        return Ok(Linked::Text { row, format, kind: field.kind });
    }
    if !field.known || !matches!(field.kind, Kind::Number | Kind::Currency) {
        return Err(Problem::bad(format!(
            "field {} of shape {id} is a {} field, and {} draws a number: give a number or currency field",
            quoted(&row),
            field.type_word(),
            request.design.id
        )));
    }
    let value = if field.value.trim().is_empty() {
        0.0
    } else {
        let Some(value) = diacraft_calc::parse_decimal(field.value.trim()).filter(|v| v.is_finite()) else {
            return Err(Problem::failed(format!("field {} of shape {id} holds no number", quoted(&row))));
        };
        value
    };
    // A number with a unit of measure has a value in inches or days: only a plain number, a percentage and money are drawn, so that `min` and `max` mean what the field shows.
    let unit = field.unit.as_deref().map(str::trim).filter(|u| !u.is_empty());
    let percent = unit.and_then(diacraft_units::parse_unit) == Some(diacraft_units::Unit::Percent);
    let plain = unit.is_none_or(|u| u.eq_ignore_ascii_case("NUM") || diacraft_units::parse_unit(u) == Some(diacraft_units::Unit::Unitless));
    if field.kind == Kind::Number && !(plain || percent) {
        return Err(Problem::bad(format!(
            "field {} of shape {id} holds a measurement, and {} draws a plain number, a percentage or money",
            quoted(&row),
            request.design.id
        )));
    }
    let scale = if percent { 100.0 } else { 1.0 };
    let (min, max) = (stored(request.min.unwrap_or(0.0) / scale), stored(request.max.unwrap_or(100.0) / scale));
    let share = share_of(value, min, max)
        .ok_or_else(|| Problem::bad(format!("shape {id}: the maximum must be above the minimum, and their difference a finite number")))?;
    Ok(Linked::Number { row, min, max, share })
}

/// The formula of the field of a tag: the row of the shape. **A date that was never set is a plain 0**, which a date picture would show as the end of 1899, so it shows nothing, as
/// the Shape Data window does.
fn text_formula(host: u32, row: &str, kind: Kind) -> String {
    let value = format!("Sheet.{host}!Prop.{row}");
    if kind == Kind::Date { format!("IF({value}=0,\"\",{value})") } else { value }
}

/// The size of a design in the drawing units of a page, `k` of them to a paper inch.
fn size_of(design: &Design, k: f64) -> (f64, f64) {
    (design.size.0 / UNITS_PER_INCH * k, design.size.1 / UNITS_PER_INCH * k)
}

/// The parts of a design: **the field**, a rectangle of the whole of it with no fill and no line, under the parts of the recipe. It holds the box of the group to the field in a format that takes a
/// group's box from its members (an `.odg`), whatever the recipe leaves empty.
fn parts_of(design: &Design, share: &Share) -> Vec<Part> {
    let mut parts = vec![Part::new(FIELD_PART, (0.0, 0.0, design.size.0, design.size.1)).rectangle()];
    parts.extend((design.draw)(share));
    parts
}

/// The graphic `id` of `design` with its members numbered after it, for the shape `shown` or as a sample.
fn graphic_shape(id: u32, design: &Design, k: f64, shown: Option<(&Linked, u32, (f64, f64), f64)>, stand: &Stand) -> Shape {
    let size = size_of(design, k);
    let (share, words) = match shown {
        Some((Linked::Number { share, .. }, ..)) => (*share, false),
        Some((Linked::Text { .. }, ..)) => (design.sample, true),
        _ => (design.sample, false),
    };
    let share = Share { reference: format!("Sheet.{id}!User.{SHARE_ROW}"), value: share, words };
    let graphic = Graphic { id, field: design.size, size };
    let members: Vec<Shape> = parts_of(design, &share).iter().zip(1_u32..).map(|(part, n)| member(id.saturating_add(n), part, graphic)).collect();
    let mut user = vec![user_text(MARK_ROW, design.id)];
    if let Some((linked, host, _, host_width)) = shown {
        user.push(user_formula(HOST_ROW, format!("Sheet.{host}!Width"), host_width));
        match linked {
            Linked::No => {}
            Linked::Text { row, .. } => user.push(user_text(FIELD_ROW, row)),
            Linked::Number { row, min, max, share } => {
                user.push(user_text(FIELD_ROW, row));
                user.push(user_number(MIN_ROW, *min));
                user.push(user_number(MAX_ROW, *max));
                let formula = format!(
                    "IFERROR(IF(User.{MAX_ROW}>User.{MIN_ROW},MIN(1,MAX(0,(Sheet.{host}!Prop.{row}-User.{MIN_ROW})/(User.{MAX_ROW}-User.{MIN_ROW}))),0),0)"
                );
                user.push(user_formula(SHARE_ROW, formula, *share));
            }
        }
    } else if design.follows == Some(Follows::Number) {
        user.push(user_number(SHARE_ROW, design.sample));
    }
    group(id, members, size, stand, user)
}

/// Applies a design to the shapes `request.ids` stand for, each its own graphic, in place of any graphic a shape had. Everything is checked before anything is written.
pub fn apply(doc: &mut Document, page: u32, request: &Request<'_>) -> Result<Applied, Problem> {
    require_page(doc, page)?;
    check_request(request)?;
    let (plans, old, old_count) = {
        let graphics = graphics_on(doc, page)?;
        let hosts = hosts(doc, page, request.ids, &graphics)?;
        let named = super::scan::Named::of(doc, page, hosts.iter().copied())?;
        let mut plans = Vec::with_capacity(hosts.len());
        for id in &hosts {
            let at = named.require(*id)?;
            if doc.shape(&at).is_some_and(|s| s.kind == ShapeType::Guide) {
                return Err(Problem::bad(format!("shape {id} is a guide and holds no data to show")));
            }
            plans.push((*id, linked(doc, &at, *id, request)?));
        }
        let wanted: HashSet<u32> = hosts.iter().copied().collect();
        let replaced: Vec<&Found<'_>> = graphics.iter().filter(|g| g.host.is_some_and(|h| wanted.contains(&h))).collect();
        let old_count: usize = replaced.iter().map(|g| subtree_ids(g.shape).len()).sum();
        (plans, replaced.iter().map(|g| g.id).collect::<Vec<u32>>(), old_count)
    };
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    let design = request.design;
    let per = parts_of(design, &Share { reference: String::new(), value: design.sample, words: design.follows == Some(Follows::Text) }).len() + 1;
    if count.saturating_sub(old_count).saturating_add(per.saturating_mul(plans.len())) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    if !old.is_empty() {
        delete_shapes(doc, page, &old)?;
    }
    let before = doc.clone();
    let k = units_per_inch(doc, page);
    let gap = GAP / UNITS_PER_INCH * k;
    let mut next = highest.max(request.above);
    let mut made: Vec<(u32, u32, Shape)> = Vec::with_capacity(plans.len());
    {
        let named = super::scan::Named::of(doc, page, plans.iter().map(|p| p.0))?;
        let reader = Reader::new(doc);
        for (host, linked) in &plans {
            let at = named.require(*host)?;
            let sheet = SheetRef::Shape(at.clone());
            let width = reader.number(&sheet, "Width");
            let foot = reader.to_page(&at, (width * 0.5, 0.0));
            let (w, h) = size_of(design, k);
            let now = (foot.0, foot.1 - h * 0.5 - gap);
            if !(now.0.is_finite() && now.1.is_finite() && width.is_finite() && w.is_finite()) {
                return Err(Problem::failed(format!("shape {host} has no box on the page")));
            }
            let id = next.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
            next = u32::try_from(per - 1).ok().and_then(|n| id.checked_add(n)).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
            let stand = Stand::Below { host: *host, gap, now };
            made.push((*host, id, graphic_shape(id, design, k, Some((linked, *host, now, width)), &stand)));
        }
    }
    let base = doc.page(page).map_or(0, |p| p.shapes.len());
    let mut applied = Applied { made: Vec::with_capacity(made.len()), highest: next };
    let mut ids = Vec::with_capacity(made.len());
    for (host, id, shape) in made {
        page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(shape));
        applied.made.push(Made { shape: host, graphic: id });
        ids.push(id);
    }
    super::settle::settle(doc, &before, page, &ids, &[])?;
    // The text of a field is a field of the tag's text, which reads the shape's row and follows it.
    for (n, (plan, made)) in plans.iter().zip(&applied.made).enumerate() {
        let (_, Linked::Text { row, format, kind }) = plan else { continue };
        let place = u32::try_from(base.saturating_add(n)).map_err(|_| Problem::failed("a page holds too many shapes"))?;
        let (at_member, tag_id) = doc
            .page(page)
            .and_then(|p| p.shapes.iter().nth(base.saturating_add(n)))
            .and_then(|g| {
                let at = g.children.iter().position(|c| user_value(c, PART_ROW).as_deref() == Some(TAG_PART))?;
                Some((u32::try_from(at).ok()?, g.children.get(at)?.id))
            })
            .ok_or_else(|| Problem::failed("the tag went away"))?;
        let tag = ShapeRef { owner: Owner::Page(page), path: vec![place, at_member] };
        let formula = text_formula(made.shape, row, *kind);
        let planned = fields::plan(doc, &tag, "custom", None, Some(&formula), format.as_deref())?;
        fields::insert_field(doc, page, tag_id, None, &planned, &fields::Env::none())?;
    }
    Ok(applied)
}

/// Takes the graphics off: those that `ids` name (or hold the `ID`s of), and those that show the shapes `ids` name. → the graphics taken away, in document order.
pub fn remove(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let going: Vec<u32> = {
        let graphics = graphics_on(doc, page)?;
        let (mut named_graphics, mut named_shapes) = (HashSet::new(), HashSet::new());
        for stands in stand_for(doc, page, ids, &graphics)? {
            match stands {
                Stands::Graphic { graphic, .. } => named_graphics.insert(graphic),
                Stands::Shape(id) => named_shapes.insert(id),
            };
        }
        graphics.iter().filter(|g| named_graphics.contains(&g.id) || g.host.is_some_and(|h| named_shapes.contains(&h))).map(|g| g.id).collect()
    };
    if !going.is_empty() {
        delete_shapes(doc, page, &going)?;
    }
    Ok(going)
}

/// What a graphic of a page shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Info {
    pub graphic: u32,
    /// The shape it shows.
    pub shape: Option<u32>,
    /// The design its mark names, and the design's name when DiaCraft has it.
    pub design: String,
    pub name: Option<&'static str>,
    /// Whether it follows a field of that shape.
    pub linked: bool,
    pub field: Option<String>,
    /// The ends of the range, in the field's unit, and the share of it drawn, for a design that follows a number.
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub share: Option<f64>,
}

/// The graphics of a page, in drawing order: every one, or those of shape `id` (or the graphic `id` is or is in).
pub fn list(doc: &Document, page: u32, id: Option<u32>) -> Result<Vec<Info>, Problem> {
    let graphics = graphics_on(doc, page)?;
    let only: Option<Stands> = match id {
        Some(id) => stand_for(doc, page, &[id], &graphics)?.into_iter().next(),
        None => None,
    };
    let chosen: Vec<&Found<'_>> = graphics
        .iter()
        .filter(|g| match only {
            None => true,
            Some(Stands::Graphic { graphic, .. }) => g.id == graphic,
            Some(Stands::Shape(host)) => g.host == Some(host),
        })
        .collect();
    let hosts = super::scan::Named::of(doc, page, chosen.iter().filter_map(|g| g.host))?;
    chosen
        .iter()
        .map(|g| {
            let design_id = user_value(g.shape, MARK_ROW).unwrap_or_default();
            let field = user_value(g.shape, FIELD_ROW);
            let linked = field.is_some() && g.host.is_some();
            // The range reads in the field's unit: a percentage's ends are held as shares of one.
            let percent = g.host.and_then(|h| hosts.get(h)).zip(field.as_deref()).is_some_and(|(at, row)| {
                super::shapedata::read_at(doc, at).is_ok_and(|l| {
                    l.fields.iter().any(|f| {
                        f.row.eq_ignore_ascii_case(row)
                            && f.unit.as_deref().and_then(diacraft_units::parse_unit) == Some(diacraft_units::Unit::Percent)
                    })
                })
            });
            let scale = if percent { 100.0 } else { 1.0 };
            Ok(Info {
                graphic: g.id,
                shape: g.host,
                name: design(&design_id).map(|d| d.name),
                design: design_id,
                linked,
                field,
                min: user_amount(g.shape, MIN_ROW).map(|v| v * scale),
                max: user_amount(g.shape, MAX_ROW).map(|v| v * scale),
                share: user_amount(g.shape, SHARE_ROW),
            })
        })
        .collect()
}

/// A page the size of the design with its sample on it: what a gallery tile is a picture of.
pub fn sample(id: &str) -> Result<Document, Problem> {
    let Some(design) = design(id) else { return Err(Problem::bad(format!("there is no data graphic design {}", crate::error::shown(id)))) };
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page().map(|p| p.id).ok_or_else(|| Problem::failed("a new drawing has no page"))?;
    let (width, height) = ((design.size.0 + 2.0 * SAMPLE_MARGIN) / UNITS_PER_INCH, (design.size.1 + 2.0 * SAMPLE_MARGIN) / UNITS_PER_INCH);
    let inches = |n: f64| CellEdit::Cell(Cell::constant(Value::from_text(&crate::stencil::number_text(n))).with_unit("IN"));
    write_cells(
        &mut doc,
        vec![
            (SheetRef::Page(page), CellAddr::direct("PageWidth"), inches(width)),
            (SheetRef::Page(page), CellAddr::direct("PageHeight"), inches(height)),
        ],
    )?;
    let k = units_per_inch(&doc, page);
    let shape = graphic_shape(1, design, k, None, &Stand::At(width * 0.5, height * 0.5));
    let before = doc.clone();
    page_mut(&mut doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(shape));
    super::settle::settle(&mut doc, &before, page, &[1], &[])?;
    Ok(doc)
}

// ---- a tag follows the data it shows ------------------------------------------------------------------------------------------

/// The drawing before a commit, when the commit changes Shape Data (a cell of a `Property` section): the one change that can alter the text a tag shows.
pub(super) fn watch(doc: &Document, changes: &diacraft_calc::Changes) -> Option<Document> {
    let data = |addr: &CellAddr| addr.section.as_ref().is_some_and(|s| s.name.as_str() == "Property");
    changes.cells.iter().any(|(_, addr)| data(addr)).then(|| doc.clone())
}

/// After a commit that changed Shape Data: the text of each tag whose field the commit worked out is shown again. A field that reads another shape's cell is a cell of its own shape that no edit
/// wrote, so the refresh of the edited shapes does not reach it. Only the members of data graphics and the data callouts that show rows are looked at.
pub(super) fn refresh_tags(doc: &mut Document, page: u32, before: &Document) -> Result<(), Problem> {
    let worked = diacraft_calc::changes_between(before, doc, page);
    let tags: Vec<(SheetRef, CellAddr)> = worked
        .cells
        .into_iter()
        .filter(|(sheet, addr)| {
            let SheetRef::Shape(at) = sheet else { return false };
            addr.section.as_ref().is_some_and(|s| s.name.as_str() == "Field")
                && doc.shape(at).is_some_and(|s| user_cell(s, PART_ROW).is_some() || user_cell(s, super::callout_fields::ROWS_ROW).is_some())
        })
        .collect();
    if tags.is_empty() {
        return Ok(());
    }
    let mut steps = fields::MAX_STEPS;
    fields::refresh_reached(doc, page, &tags, |wanted| wanted, &mut steps)
}

// ---- what happens to a graphic when its shape is moved, copied or deleted --------------------------------------------------------

/// The graphics a delete takes along.
#[derive(Debug, Default)]
pub(super) struct Going {
    pub paths: Vec<Vec<u32>>,
    pub gone: BTreeSet<u32>,
}

/// The graphics that show one of the shapes in `gone` and are not among them.
pub(super) fn delete_extra(doc: &Document, page: u32, gone: &BTreeSet<u32>) -> Result<Going, Problem> {
    let mut going = Going::default();
    if gone.is_empty() {
        return Ok(going);
    }
    for g in graphics_on(doc, page)? {
        if g.host.is_some_and(|h| gone.contains(&h)) && !gone.contains(&g.id) {
            going.gone.extend(subtree_ids(g.shape));
            going.paths.push(g.path);
        }
    }
    Ok(going)
}

/// The shapes to copy with the graphics that show any of them or what is inside them, in document order. A graphic inside a group is copied with its group.
pub(super) fn with_graphics(doc: &Document, page: u32, shapes: Vec<(u32, ShapeRef)>) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let graphics = graphics_on(doc, page)?;
    if graphics.is_empty() {
        return Ok(shapes);
    }
    let copied: HashSet<u32> = shapes.iter().filter_map(|(_, at)| doc.shape(at)).flat_map(|s| subtree_ids(s)).collect();
    let more: Vec<(u32, ShapeRef)> = graphics
        .iter()
        .filter(|g| g.path.len() == 1 && !copied.contains(&g.id) && g.host.is_some_and(|h| copied.contains(&h)))
        .map(|g| (g.id, ShapeRef { owner: Owner::Page(page), path: g.path.clone() }))
        .collect();
    if more.is_empty() {
        return Ok(shapes);
    }
    let mut out = shapes;
    out.extend(more);
    out.sort_by(|a, b| a.1.path.cmp(&b.1.path));
    Ok(out)
}

/// After a paste of the shapes in `copies`: a graphic copied with the shape it shows stands by formula below the copy again, where the paste left it in that place.
pub(super) fn reanchor(doc: &mut Document, page: u32, copies: &HashSet<u32>) -> Result<(), Problem> {
    let k = units_per_inch(doc, page);
    let gap = GAP / UNITS_PER_INCH * k;
    let writes: Vec<(SheetRef, CellAddr, CellEdit)> = {
        let graphics = graphics_on(doc, page)?;
        let chosen: Vec<&Found<'_>> = graphics.iter().filter(|g| copies.contains(&g.id) && g.host.is_some_and(|h| copies.contains(&h))).collect();
        if chosen.is_empty() {
            return Ok(());
        }
        let hosts = super::scan::Named::of(doc, page, chosen.iter().filter_map(|g| g.host))?;
        let reader = Reader::new(doc);
        let mut writes = Vec::new();
        for g in chosen {
            let Some(host) = g.host else { continue };
            let Some(host_at) = hosts.get(host) else { continue };
            let at = ShapeRef { owner: Owner::Page(page), path: g.path.clone() };
            let sheet = SheetRef::Shape(at);
            let foot = reader.to_page(host_at, (reader.number(&SheetRef::Shape(host_at.clone()), "Width") * 0.5, 0.0));
            let height = reader.number(&sheet, "Height");
            let want = (foot.0, foot.1 - height * 0.5 - gap);
            let now = (reader.number(&sheet, "PinX"), reader.number(&sheet, "PinY"));
            let near = |a: f64, b: f64| (a - b).abs() <= 1.0e-6 * k.max(1.0);
            // A graphic a person put somewhere else keeps its place.
            if g.path.len() != 1 || !(near(now.0, want.0) && near(now.1, want.1)) {
                continue;
            }
            let (x, y) = stand_formulas(host, gap);
            for (name, formula, value) in [("PinX", x, want.0), ("PinY", y, want.1)] {
                let cell = Cell::with_formula(&formula, Some(Value::from_text(&crate::stencil::number_text(value)))).with_unit("IN");
                writes.push((sheet.clone(), CellAddr::direct(name), CellEdit::Cell(cell)));
            }
        }
        writes
    };
    if writes.is_empty() {
        return Ok(());
    }
    let cells: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())).collect();
    write_cells(doc, writes)?;
    super::settle::settle_cells(doc, page, cells)
}

/// Takes out of a move the graphics that stand below a shape that is moved: their formulas take them along.
pub(super) fn drop_followers<T>(doc: &Document, moved: &mut Vec<(u32, ShapeRef, T)>) {
    let graphic_hosts: HashMap<u32, u32> = moved
        .iter()
        .filter_map(|(id, at, _)| {
            let shape = doc.shape(at).filter(|s| is_graphic(s))?;
            let host = host_of(shape)?;
            // Only a graphic whose two pins still read its shape follows by itself.
            let reads_host = |name: &str| -> bool {
                let Some(cell) = shape.sheet.cell(name) else { return false };
                let FormulaSlot::Local(pin) = &cell.formula else { return false };
                sheet_refs(&pin.source).iter().any(|r| r.2 == host)
            };
            (reads_host("PinX") && reads_host("PinY")).then_some((*id, host))
        })
        .collect();
    if graphic_hosts.is_empty() {
        return;
    }
    let hosts_moved: HashSet<u32> =
        moved.iter().filter(|(id, ..)| !graphic_hosts.contains_key(id)).filter_map(|(_, at, _)| doc.shape(at)).flat_map(|s| subtree_ids(s)).collect();
    moved.retain(|(id, ..)| graphic_hosts.get(id).is_none_or(|host| !hosts_moved.contains(host)));
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_share_is_nothing_at_the_minimum_one_at_the_maximum_and_held_between_them() {
        assert_eq!(share_of(15.0, 15.0, 150.0), Some(0.0));
        assert_eq!(share_of(150.0, 15.0, 150.0), Some(1.0));
        assert_eq!(share_of(82.5, 15.0, 150.0), Some(0.5));
        assert_eq!(share_of(-4.0, 0.0, 100.0), Some(0.0));
        assert_eq!(share_of(400.0, 0.0, 100.0), Some(1.0));
        assert_eq!(share_of(-5.0, -10.0, 0.0), Some(0.5));
        // A value far outside a range with large ends is held, with no overflow shown.
        assert_eq!(share_of(f64::MAX, -1.0, 1.0), Some(1.0));
        assert_eq!(share_of(-f64::MAX, -1.0, 1.0), Some(0.0));
    }

    #[test]
    fn a_range_that_is_no_range_gives_no_share() {
        for (value, min, max) in [
            (1.0, 5.0, 5.0),
            (1.0, 10.0, 5.0),
            (f64::NAN, 0.0, 1.0),
            (0.0, f64::NAN, 1.0),
            (0.0, 0.0, f64::INFINITY),
            (0.0, f64::NEG_INFINITY, 1.0),
            (0.0, -f64::MAX, f64::MAX),
        ] {
            assert_eq!(share_of(value, min, max), None, "{value} {min} {max}");
        }
    }
}
