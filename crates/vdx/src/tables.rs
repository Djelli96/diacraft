//! The colour table and the font tables, and what the numbers of cells mean by them.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use diacraft_color::{Rgba, fixed_color};
use diacraft_container::xml::El;
use diacraft_doc::{ColorEntry, FaceName, MAX_COLOR_ENTRIES, RawAttrs};
use diacraft_sheetxml::price::{arc_str, raw_attr_bytes};

use crate::error::Error;
use crate::ns::Scope;
use crate::reader::Reader;
use crate::report::FONT_UNKNOWN;
use crate::values::whole;

/// The first number of the colour table that the fixed palette does not name.
const FIRST_OWN_COLOUR: u32 = 24;

/// The most fonts the tables may hold, a labelled choice: files hold a few dozen.
const MAX_FONTS: usize = 65_536;

/// What an entry of either table costs beside its strings: its place in the model and in the lookup.
const ENTRY_BYTES: u64 = 192;

/// The attributes of a font the model's table has, beside its name.
const FACE_ATTRIBUTES: [&str; 4] = ["UnicodeRanges", "CharSets", "Panos", "Flags"];

/// The colours of the file whose numbers the fixed palette names otherwise.
#[derive(Debug, Default)]
pub(crate) struct Palette {
    changed: BTreeMap<u32, Arc<str>>,
}

impl Palette {
    /// The colour a cell holding the number `index` takes as its value: only where the file changed an entry below 24.
    pub(crate) fn changed(&self, index: u32) -> Option<&Arc<str>> {
        self.changed.get(&index)
    }
}

/// The fonts by their numbers: the table of 2003 wins over the one of 2002.
#[derive(Debug, Default)]
pub(crate) struct Fonts {
    faces: HashMap<u32, Arc<str>>,
    entries: HashMap<u32, Arc<str>>,
}

/// What a number in a font cell names.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum FontOf {
    /// The font with this name.
    Named(Arc<str>),
    /// A 0 that names no font: the cell keeps the value 0, which is no font in the model either.
    Zero,
    /// A number other than 0 that neither table has.
    Unknown,
    /// Not a number: the value is a name already.
    Text,
}

/// The cells whose 0 is no font, whatever the tables hold. In `Font` a 0 is the number of an entry like any other.
const ZERO_IS_NO_FONT: [&str; 3] = ["AsianFont", "ComplexScriptFont", "BulletFont"];

impl Fonts {
    /// The name the table gives the number `id` in the cell `cell`: `FaceNames` first, then `Fonts`. A 0 is looked up in `Font` only.
    pub(crate) fn named(&self, cell: &str, id: u32) -> Option<&Arc<str>> {
        if id == 0 && ZERO_IS_NO_FONT.contains(&cell) {
            return None;
        }
        self.faces.get(&id).or_else(|| self.entries.get(&id))
    }

    /// What `value` names in the cell `cell`.
    pub(crate) fn of(&self, cell: &str, value: &str) -> FontOf {
        let Ok(number) = value.trim().parse::<i64>() else { return FontOf::Text };
        let found = u32::try_from(number).ok().and_then(|id| self.named(cell, id));
        match (found, number) {
            (Some(name), _) => FontOf::Named(Arc::clone(name)),
            (None, 0) => FontOf::Zero,
            (None, _) => FontOf::Unknown,
        }
    }
}

impl Reader<'_> {
    /// Reads `Colors`: the entries from 24 on are the model's table, and those below it that differ from the fixed palette change the cells that name them.
    pub(crate) fn colours(&mut self, el: &El, sc: &Scope) -> Result<Vec<ColorEntry>, Error> {
        let mut table = Vec::new();
        for child in el.elements() {
            let Some(_) = self.ours(sc, child, "ColorEntry")? else { continue };
            let Some(ix) = child.attr("IX").and_then(whole) else {
                self.notes.bad_value("IX", child.attr("IX").unwrap_or_default());
                continue;
            };
            let written = child.attr("RGB").unwrap_or_default();
            let parsed = colour(written);
            if parsed.is_none() {
                self.notes.bad_value("RGB", written);
            }
            let rgb: Arc<str> = Arc::from(if parsed.is_some() { written } else { "#000000" });
            self.sheets.take_bytes(ENTRY_BYTES.saturating_add(arc_str(rgb.len())))?;
            if ix < FIRST_OWN_COLOUR {
                if fixed_color(i64::from(ix)) != Rgba::from_hex(&rgb) {
                    self.palette.changed.entry(ix).or_insert(rgb);
                }
                continue;
            }
            if table.len() >= MAX_COLOR_ENTRIES {
                return Err(Error::TooMuch { what: "colours", most: MAX_COLOR_ENTRIES as u64 });
            }
            table.push(ColorEntry { ix, rgb });
        }
        Ok(table)
    }

    /// Reads `FaceNames`: the model's font table, and the names of the numbers.
    pub(crate) fn faces(&mut self, el: &El, sc: &Scope) -> Result<Vec<FaceName>, Error> {
        self.fonts_in(el, sc, "FaceName", true)
    }

    /// Reads `Fonts`, the table of 2002. Its names stand for numbers the other table does not have, and it is the model's table in a file that has no other.
    pub(crate) fn old_fonts(&mut self, el: &El, sc: &Scope) -> Result<Vec<FaceName>, Error> {
        self.fonts_in(el, sc, "FontEntry", false)
    }

    fn fonts_in(&mut self, el: &El, sc: &Scope, local: &str, faces: bool) -> Result<Vec<FaceName>, Error> {
        let mut table = Vec::new();
        for child in el.elements() {
            let Some(_) = self.ours(sc, child, local)? else { continue };
            let Some(name) = child.attr("Name").filter(|name| !name.is_empty()) else { continue };
            if table.len() >= MAX_FONTS {
                return Err(Error::TooMuch { what: "fonts", most: MAX_FONTS as u64 });
            }
            let mut raw = RawAttrs::new();
            let mut bytes = ENTRY_BYTES.saturating_add(arc_str(name.len()));
            for attribute in FACE_ATTRIBUTES {
                if let Some(value) = child.attr(attribute) {
                    bytes = bytes.saturating_add(raw_attr_bytes(0, attribute.len(), value.len()));
                    raw.push(attribute, value);
                }
            }
            self.sheets.take_bytes(bytes)?;
            let name_u: Arc<str> = Arc::from(name);
            if let Some(id) = child.attr("ID").and_then(whole) {
                let names = if faces { &mut self.fonts.faces } else { &mut self.fonts.entries };
                names.entry(id).or_insert_with(|| Arc::clone(&name_u));
            }
            table.push(FaceName { name_u, raw, ext: Default::default() });
        }
        Ok(table)
    }

    /// The value the font cell `cell` holds in the model, for the value the file gives it: a number is looked up, and one that names nothing is the value
    /// 0 (never an empty value), counted unless it is 0.
    pub(crate) fn font_name(&mut self, cell: &str, value: &str) -> Arc<str> {
        match self.fonts.of(cell, value) {
            FontOf::Named(name) => name,
            FontOf::Zero => Arc::from("0"),
            FontOf::Unknown => {
                self.notes.note(FONT_UNKNOWN, value.trim());
                Arc::from("0")
            }
            FontOf::Text => Arc::from(value),
        }
    }
}

/// A colour as the table writes it: `#` and six hexadecimal digits.
fn colour(text: &str) -> Option<Rgba> {
    let digits = text.strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit())).then(|| Rgba::from_hex(text)).flatten()
}

#[cfg(test)]
mod tests;
