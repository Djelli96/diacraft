//! The text a field shows: the result of the `Value` cell of a `Field` row, put through the row's `Format`
//! picture. The pictures are the ones `FORMAT` reads, so a field shows what `FORMAT(value, picture)` gives.
//!
//! **Project rule (ours; the specs say only that `Format` turns the value into text).** A picture that is empty leaves a text as it is, and a number as plain digits
//! (the form); a date or a duration with no picture is not worked out here (`None`: the caller keeps the text the field already shows), since no document says what the default
//! picture of a date is. A length whose cell names no unit (the drawing's default unit) shows in inches. A value that is an error, a colour, a point or an unsupported function's has no text (`None`).
//!
//! **A text a shape inherits from its master** (the last sentence) shows, in each field, the shape's own
//! `Field` row of that `IX`, and not the characters stored in the master's `fld` (those are the master's own displayed form). [`inherited_parts`] is **the one reader of such a
//! text** (project rule): the renderer, the engine's text readers (the editors, Find, copy as text, `text.update_fields`) and the text measure read it.
//! It reads what was saved, as a viewer does: the row's `Value` found by inheritance (the instance's own row merged over the master's) through the row's `Format`, a `Type` 5
//! row's plain number as a date serial. **A row the shape does not hold** (no cell of it is the shape's own) is the master's, whose displayed form is the
//! master's stored characters, and those stand; so does a value that has no text (an error, a colour, a point).

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Resolver, RowKey, ShapeRef, SheetRef, Source, Text, TextPart};
use diacraft_units::{Quantity, Unit};
use jiff::SignedDuration;
use jiff::civil::DateTime;

use crate::eval::Clock;
use crate::picture::{self, Cast, Locale, Subject};
use crate::store::{datetime_to_serial, decode, serial_to_iso};
use crate::strnum::format_number;
use crate::value::Value;

/// The most distinct fields of one inherited text that [`inherited_parts`] works out for a shape (as many as a shape holds, the engine's `MAX_FIELDS`): a field past them
/// shows the master's characters.
pub const MAX_INHERITED_FIELDS: usize = 1_024;

/// The `Type` of a date field.
const DATE_TYPE: f64 = 5.0;

/// The text `value` shows through the picture `picture` (a `Field` row's `Format`), in the marks of the language `language` (`en-US` when `None`); `None` when it is no text this can say
/// (see the module).
pub fn field_text(value: &Value, picture: &str, language: Option<&str>) -> Option<String> {
    let subject = match value {
        Value::Text(text) => Subject::Text(text.to_string()),
        Value::Number(q) if q.unit == Unit::Date => Subject::Date(q.stored),
        // A length in the drawing's default unit (a cell that no `U` says the unit of) shows in inches, which is what the drawing unit is (ours).
        Value::Number(q) if q.unit == Unit::DrawingDefault => Subject::Number(Quantity::new(q.stored, Unit::Inch)),
        Value::Number(q) => Subject::Number(*q),
        Value::Currency { amount, .. } => Subject::Number(Quantity::new(*amount, Unit::Unitless)),
        _ => return None,
    };
    let picture = picture.trim();
    if picture.is_empty() {
        return match subject {
            Subject::Text(text) => Some(text),
            Subject::Number(q) => Some(format_number(q.stored)),
            Subject::Date(_) => None,
        };
    }
    let marks = language.map_or(Locale::EN_US, Locale::of_tag);
    picture::format(&subject, picture, Cast::NONE, marks).ok()
}

/// The value a field shows, for a row whose `Type` is `type_cell`: **a `Type` 5 (date) row whose value is a plain number with no unit is a date serial** (days since 1899-12-30),
/// and any other value is itself.
pub fn as_field_value(value: Value, type_cell: Option<f64>) -> Value {
    match value {
        Value::Number(q) if type_cell == Some(DATE_TYPE) && q.unit == Unit::Unitless => Value::date(q.stored),
        other => other,
    }
}

/// The address of cell `cell` of the `Field` row `ix`.
fn field_addr(ix: u32, cell: &str) -> CellAddr {
    CellAddr::in_row("Field", None, RowKey::Ix(ix), cell)
}

/// A cell's saved value, found by inheritance, as its `V` and `U` hold it, and whether the sheet asked holds it; `None` for a cell with no value saved on the way to it, and for
/// one whose last evaluation failed (`E`).
fn saved<'a>(res: &Resolver<'a>, sheet: &SheetRef, addr: &CellAddr) -> Option<(&'a str, Option<&'a str>, bool)> {
    let found = res.resolve(sheet, addr)?;
    let cell = found.value.cell?;
    if cell.error.is_some() {
        return None;
    }
    let held = cell.value.as_ref()?;
    Some((held.text(), cell.unit.as_deref(), found.value.source == Source::Local))
}

/// The text the field `ix` of a text that the shape `at` inherits from its master shows, in the marks of `language`: the shape's `Field` row of that `IX`, its
/// `Value` as saved through its `Format` ([`field_text`], [`as_field_value`]). `None` when the shape holds no cell of the row (the master's characters are its displayed form),
/// when no value is saved, and when the value has no text: the caller shows the master's characters.
pub fn saved_field_text(res: &Resolver<'_>, at: &ShapeRef, ix: u32, language: Option<&str>) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    let (value, unit, own_value) = saved(res, &sheet, &field_addr(ix, "Value"))?;
    let format = saved(res, &sheet, &field_addr(ix, "Format"));
    let kind = saved(res, &sheet, &field_addr(ix, "Type"));
    if !(own_value || format.is_some_and(|f| f.2) || kind.is_some_and(|k| k.2)) {
        return None;
    }
    // The picture is the text `Format` holds: one that looks like a number (`0.0`) is a picture, and no number.
    let picture = format.map_or("", |f| f.0);
    let type_cell = kind.and_then(|k| crate::strnum::parse_decimal(k.0));
    field_text(&as_field_value(decode(value, unit, None), type_cell), picture, language)
}

/// **The parts of a master's text as the shape `at` that inherits them shows them**: each field shows the shape's own row ([`saved_field_text`]), and the
/// master's stored characters where that gives none. The language is the drawing's. Borrowed when no field shows other characters; at most [`MAX_INHERITED_FIELDS`] distinct
/// fields are worked out, each once however often the text names it.
pub fn inherited_parts<'p>(res: &Resolver<'_>, at: &ShapeRef, parts: &'p [TextPart]) -> Cow<'p, [TextPart]> {
    if !parts.iter().any(|p| matches!(p, TextPart::Fld { .. })) {
        return Cow::Borrowed(parts);
    }
    let language = res.document().props.language.clone();
    let mut worked: HashMap<u32, Option<Arc<str>>> = HashMap::new();
    let mut out: Option<Vec<TextPart>> = None;
    for (n, part) in parts.iter().enumerate() {
        let TextPart::Fld { ix, text } = part else { continue };
        let shown = match worked.get(ix) {
            Some(known) => known.clone(),
            None if worked.len() < MAX_INHERITED_FIELDS => {
                let made = saved_field_text(res, at, *ix, language.as_deref()).map(Arc::<str>::from);
                worked.insert(*ix, made.clone());
                made
            }
            None => None,
        };
        let Some(shown) = shown.filter(|s| s.as_ref() != text.as_ref()) else { continue };
        let parts_out = out.get_or_insert_with(|| parts.to_vec());
        if let Some(TextPart::Fld { text: slot, .. }) = parts_out.get_mut(n) {
            *slot = shown;
        }
    }
    out.map_or(Cow::Borrowed(parts), Cow::Owned)
}

/// [`inherited_parts`] for the whole `Text` of a master that the shape `at` shows: the master's own `Text` when no field shows other characters, and otherwise one made for the shape,
/// with the master's ODF data.
pub fn inherited_text(res: &Resolver<'_>, at: &ShapeRef, master: &Arc<Text>) -> Arc<Text> {
    match inherited_parts(res, at, &master.parts) {
        Cow::Borrowed(_) => Arc::clone(master),
        Cow::Owned(parts) => Arc::new(Text { parts, ext: master.ext.clone() }),
    }
}

/// What `FIELDPICTURE(code)` gives: the text a `Format` cell holds for a field picture code. Empty for a code that names none.
pub fn field_picture(code: u32) -> String {
    picture::field_picture(code)
}

/// The date and time of `unix_seconds` (since 1970, UTC) on the UTC calendar; `None` past the years the calendar holds.
fn utc_datetime(unix_seconds: i64) -> Option<DateTime> {
    let at = jiff::Timestamp::from_second(unix_seconds).ok()?;
    Some(jiff::tz::TimeZone::UTC.to_datetime(at))
}

/// The clock of a wall time given as seconds since 1970 (UTC) and the machine's offset from UTC in seconds: what `NOW()` reads. `now` is `None` past the years the calendar holds.
pub fn clock_at(unix_seconds: i64, utc_offset_seconds: i32) -> Clock {
    let now = utc_datetime(unix_seconds).and_then(|dt| dt.checked_add(SignedDuration::from_secs(i64::from(utc_offset_seconds))).ok());
    Clock { now, utc_offset_seconds }
}

/// `unix_seconds` as the `YYYY-MM-DDThh:mm:ssZ` text the core properties hold their dates in (`created`, `modified`, `lastPrinted`); `None` past the years the calendar holds.
pub fn utc_iso(unix_seconds: i64) -> Option<String> {
    let iso = serial_to_iso(datetime_to_serial(utc_datetime(unix_seconds)?))?;
    Some(format!("{iso}Z"))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    fn text(s: &str) -> Value {
        Value::Text(Arc::from(s))
    }

    #[test]
    fn a_text_is_itself_with_no_picture_and_a_number_is_plain_digits() {
        assert_eq!(field_text(&text("Ann"), "", None).as_deref(), Some("Ann"));
        assert_eq!(field_text(&text("Ann"), "  ", None).as_deref(), Some("Ann"));
        assert_eq!(field_text(&Value::Number(Quantity::new(3.0, Unit::Unitless)), "", None).as_deref(), Some("3"));
        assert_eq!(field_text(&Value::Number(Quantity::new(2.5, Unit::Unitless)), "", None).as_deref(), Some("2.5"));
    }

    #[test]
    fn a_length_in_the_drawings_default_unit_shows_in_inches() {
        let width = Value::Number(Quantity::new(3.0, Unit::DrawingDefault));
        assert_eq!(field_text(&width, "0.00 u", None), field_text(&Value::Number(Quantity::new(3.0, Unit::Inch)), "0.00 u", None));
        assert!(field_text(&width, "0.00 u", None).is_some_and(|s| s.starts_with("3.00")));
    }

    #[test]
    fn a_picture_shapes_the_value() {
        assert_eq!(field_text(&Value::Number(Quantity::new(12.4321, Unit::Unitless)), "0.00", None).as_deref(), Some("12.43"));
        assert_eq!(field_text(&text("ann"), "@", None).as_deref(), Some("ann"));
        // 2025-01-02 as a serial.
        let serial = crate::iso_to_serial("2025-01-02T00:00:00").expect("a date");
        let date = Value::date(serial);
        assert_eq!(field_text(&date, "yyyy-MM-dd", None).as_deref(), Some("2025-01-02"));
        assert_eq!(field_text(&date, "MMMM d, yyyy", None).as_deref(), Some("January 2, 2025"));
        assert_eq!(field_text(&date, &field_picture(204), None).as_deref(), Some("2025-01-02"));
    }

    #[test]
    fn the_clock_and_the_property_text_of_a_unix_time_are_the_utc_calendar_shifted_by_the_offset() {
        // 2026-01-01T00:00:00Z.
        let seconds = 1_767_225_600;
        assert_eq!(utc_iso(seconds).as_deref(), Some("2026-01-01T00:00:00Z"));
        assert_eq!(clock_at(seconds, 0).now.map(|d| d.to_string()).as_deref(), Some("2026-01-01T00:00:00"));
        assert_eq!(clock_at(seconds, 3_600).now.map(|d| d.to_string()).as_deref(), Some("2026-01-01T01:00:00"));
        assert_eq!(clock_at(seconds, -3_600).now.map(|d| d.to_string()).as_deref(), Some("2025-12-31T23:00:00"));
        assert_eq!(clock_at(seconds, 3_600).utc_offset_seconds, 3_600);
        // Past the years the calendar holds there is no time, and no panic.
        assert_eq!(utc_iso(i64::MAX), None);
        assert_eq!(clock_at(i64::MIN, 0).now, None);
    }

    #[test]
    fn a_date_with_no_picture_and_a_value_with_no_text_say_nothing() {
        let date = Value::date(crate::iso_to_serial("2025-01-02T00:00:00").expect("a date"));
        assert_eq!(field_text(&date, "", None), None);
        assert_eq!(field_text(&Value::Error(crate::CellError::Na), "0", None), None);
        assert_eq!(field_text(&Value::unsupported("NOW"), "yyyy", None), None);
        // A picture that is not one is no text, not a panic.
        assert_eq!(field_text(&text("x"), &"0".repeat(5_000), None), None);
    }

    // ---- a text inherited from a master ------------------------------------------------------------------------------------------------------

    use diacraft_doc::{Cell, Document, Owner, Resolver, RowKey, TextPart, Value as Held};
    use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

    fn addr(ix: u32, cell: &str) -> diacraft_doc::CellAddr {
        diacraft_doc::CellAddr::in_row("Field", None, RowKey::Ix(ix), cell)
    }

    fn fld(ix: u32, shown: &str) -> TextPart {
        TextPart::Fld { ix, text: Arc::from(shown) }
    }

    /// A master shape 6 whose text is `parts`, with `Field` rows `(ix, formula, cached, format, type)`, and on page 1 instance 10 of it with the cells `own` (address, cell).
    fn instance(parts: Vec<TextPart>, rows: &[(u32, &str, &str, &str, &str)], own: Vec<(diacraft_doc::CellAddr, Cell)>) -> Document {
        let mut master = ShapeBuilder::new(6).cell("Width", "2").cell("Height", "1").text_parts(parts);
        for (ix, formula, cached, format, kind) in rows {
            master = master
                .set(addr(*ix, "Value"), Cell::with_formula(formula, Some(Held::from_text(cached))))
                .set(addr(*ix, "Format"), Cell::constant(Held::from_text(format)))
                .set(addr(*ix, "Type"), Cell::constant(Held::from_text(kind)));
        }
        let mut shape = ShapeBuilder::new(10).master(1).cell("PinX", "2").cell("PinY", "2");
        for (at, cell) in own {
            shape = shape.set(at, cell);
        }
        DocBuilder::new().master(1, MasterBuilder::new().shape(master)).page(1, PageBuilder::new().shape(shape)).build()
    }

    fn shown_on(doc: &Document) -> Vec<String> {
        let res = Resolver::new(doc);
        let at = doc.find_shape(Owner::Page(1), 10).expect("the instance");
        let parts =
            res.master_step(&at).ok().flatten().and_then(|step| res.shape(&step.shape)).and_then(|m| m.text.clone()).expect("the master's text");
        inherited_parts(&res, &at, &parts.parts)
            .iter()
            .filter_map(|p| match p {
                TextPart::Chars(c) => Some(c.to_string()),
                TextPart::Fld { text, .. } => Some(text.to_string()),
                _ => None,
            })
            .collect()
    }

    fn cached(v: &str) -> Cell {
        Cell::inherited(Some(Held::from_text(v)))
    }

    #[test]
    fn an_inherited_field_shows_the_instances_own_row_through_the_masters_format() {
        // The instance's cache, not the master's characters.
        let doc = instance(
            vec![fld(0, "Plain tag")],
            &[(0, "Prop.Label", "Plain tag", "@", "0")],
            vec![(addr(0, "Value"), cached("Amber parcel").with_unit("STR"))],
        );
        assert_eq!(shown_on(&doc), ["Amber parcel"]);
        // A second field with a number picture shows the instance's 7 as `7.0`, beside the characters between.
        let doc = instance(
            vec![fld(0, "Plain tag"), TextPart::Chars(Arc::from(" ")), fld(1, "1.0")],
            &[(0, "Prop.Label", "Plain tag", "@", "0"), (1, "Prop.Size", "1", "0.0", "2")],
            vec![(addr(0, "Value"), cached("Amber parcel").with_unit("STR")), (addr(1, "Value"), cached("7"))],
        );
        assert_eq!(shown_on(&doc), ["Amber parcel", " ", "7.0"]);
    }

    #[test]
    fn a_date_row_cached_as_a_plain_number_is_a_date_serial() {
        // `Type` 5, the instance's 46000 with no unit, through the date picture.
        let doc = instance(vec![fld(0, "1/1/2020")], &[(0, "NOW()", "43831", "{{yyyy-MM-dd}}", "5")], vec![(addr(0, "Value"), cached("46000"))]);
        assert_eq!(shown_on(&doc), ["2025-12-09"]);
        assert_eq!(as_field_value(Value::num(46000.0), Some(5.0)), Value::date(46000.0));
        assert_eq!(as_field_value(Value::num(46000.0), Some(2.0)), Value::num(46000.0), "only a date row");
        assert_eq!(as_field_value(text("x"), Some(5.0)), text("x"));
    }

    #[test]
    fn a_row_the_instance_does_not_hold_and_a_value_with_no_text_show_the_masters_characters() {
        // No cell of the row on the instance: the master's displayed form stands, and the parts are the master's own.
        let doc = instance(vec![fld(0, "Plain tag")], &[(0, "Prop.Label", "Plain tag", "@", "0")], vec![]);
        assert_eq!(shown_on(&doc), ["Plain tag"]);
        let res = Resolver::new(&doc);
        let at = doc.find_shape(Owner::Page(1), 10).expect("the instance");
        let parts = vec![fld(0, "Plain tag")];
        assert!(matches!(inherited_parts(&res, &at, &parts), Cow::Borrowed(_)), "nothing changed is nothing copied");
        assert_eq!(saved_field_text(&res, &at, 0, None), None);
        // An error and a colour have no text.
        let error = Cell { error: Some(Arc::from("#REF!")), ..cached("x") };
        let doc = instance(vec![fld(0, "Plain tag")], &[(0, "Prop.Label", "Plain tag", "@", "0")], vec![(addr(0, "Value"), error)]);
        assert_eq!(shown_on(&doc), ["Plain tag"]);
        let doc = instance(vec![fld(0, "Plain tag")], &[(0, "Prop.Label", "Plain tag", "0", "2")], vec![(addr(0, "Value"), cached("#00ff00"))]);
        assert_eq!(shown_on(&doc), ["Plain tag"]);
        // A text with no field is borrowed whatever the instance holds.
        let plain = vec![TextPart::Chars(Arc::from("Tag"))];
        assert!(matches!(inherited_parts(&res, &at, &plain), Cow::Borrowed(_)));
    }

    #[test]
    fn a_text_of_more_fields_than_are_worked_out_shows_the_masters_characters_past_them() {
        let count = u32::try_from(MAX_INHERITED_FIELDS).expect("fits") + 2;
        let parts: Vec<TextPart> = (0..count).map(|ix| fld(ix, "m")).collect();
        let rows: Vec<(u32, String)> = (0..count).map(|ix| (ix, format!("{ix}"))).collect();
        let mut own = Vec::new();
        for (ix, v) in &rows {
            own.push((addr(*ix, "Value"), cached(v)));
        }
        let doc = instance(parts, &[(0, "1", "1", "0", "2")], own);
        let shown = shown_on(&doc);
        assert_eq!(shown.len(), count as usize);
        assert_eq!(shown.first().map(String::as_str), Some("0"));
        assert_eq!(shown.last().map(String::as_str), Some("m"), "past the cap the master's characters stand");
    }
}
