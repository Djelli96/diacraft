//! What a drawing holds of languages and of kinds of text, read once a revision.
//!
//! **What is read.** Every shape of the pages and of the masters, once: the letters of its text by their script (East Asian, complex script and right to left), the cells that make a
//! group of controls worth showing for a received file (`TextDirection` or an `AsianFont` away from the default, an `AsianFont`, a `ComplexScriptFont` or a `Flags` of the same kind),
//! and the language tags its `Character` rows and its own `LangID` hold. A face or a number is **at its default** when its cell is empty or 0, or is the call that gives the theme's face
//! (`THEMEVAL`).
//!
//! **Budgets.** At most [`KINDS_BUDGET`] characters, [`MAX_SHAPES_READ`] shapes and [`MAX_ROWS_READ`] rows are read, and at most [`MAX_DOC_LANGUAGES`] tags are kept; a reading cut at any of
//! them says so ([`Held::cut`], [`Held::more_tags`]) and holds what it found until then.
//!
//! **A session reads it once a revision** ([`Kept`]): the commands that ask for the kinds or for the drawing's own tags answer from what was kept while the drawing is as it was.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::lang::{self, Tag};
use diacraft_doc::{Cell, Document, FormulaSlot, Row, Section, Shape, TextPart};
use diacraft_fonts::script::{FontSlot, script_of, slot_of_script};

/// Most characters of text one reading looks at.
pub(crate) const KINDS_BUDGET: u64 = 1_000_000;

/// Most shapes one reading visits, the pages' and the masters'.
const MAX_SHAPES_READ: u64 = 2_000_000;

/// Most rows of `Character` and `Paragraph` one reading looks at.
const MAX_ROWS_READ: u64 = 4_000_000;

/// Most language tags the drawing's own list holds.
pub(crate) const MAX_DOC_LANGUAGES: usize = 64;

/// What a drawing holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Held {
    /// The drawing holds East Asian text, or a `TextDirection` or an `AsianFont` away from the default.
    pub asian: bool,
    /// It holds text of a complex script, or a `ComplexScriptFont` away from the default.
    pub complex: bool,
    /// It holds right-to-left text, or a paragraph `Flags` away from the default.
    pub rtl: bool,
    /// The language tags it holds, sorted, at most [`MAX_DOC_LANGUAGES`].
    pub tags: Vec<Tag>,
    /// A budget of text, shapes or rows ended the reading before its last shape.
    pub cut: bool,
    /// The drawing holds more languages than [`MAX_DOC_LANGUAGES`], and the list has the first it met.
    pub more_tags: bool,
}

/// What the reading has seen and what is left of its budgets.
struct Reading {
    found: Held,
    tags: BTreeSet<Tag>,
    document: Tag,
    chars: u64,
    rows_read: u64,
}

impl Held {
    /// Reads `doc`: the shapes of its pages and masters, once.
    pub(crate) fn read(doc: &Document) -> Held {
        let mut reading = Reading { found: Held::default(), tags: BTreeSet::new(), document: lang::reading_language(doc), chars: 0, rows_read: 0 };
        for text in [doc.sheet.cell("DocLangID"), doc.styles.iter().find(|style| style.id == 0).and_then(|style| style.sheet.cell("LangID"))]
            .into_iter()
            .flatten()
            .filter_map(|cell| cell.value.as_ref())
            .map(|value| value.text())
            .chain(doc.props.language.as_deref())
        {
            reading.tag(text);
        }
        let walked = crate::across::hold::each_shape_within(doc, true, MAX_SHAPES_READ, |shape| reading.shape(shape));
        let mut found = reading.found;
        found.cut |= walked.is_err();
        found.tags = reading.tags.into_iter().collect();
        found
    }
}

impl Reading {
    fn shape(&mut self, shape: &Shape) {
        self.text(shape);
        if let Some(cell) = shape.sheet.cell("TextDirection") {
            self.found.asian |= away(cell);
        }
        if let Some(cell) = shape.sheet.cell("LangID") {
            self.tag(cell.value.as_ref().map_or("", |v| v.text()));
        }
        for section in shape.sheet.sections.iter() {
            match section.name.as_str() {
                "Character" => self.rows(section, Self::character),
                "Paragraph" => self.rows(section, Self::paragraph),
                _ => {}
            }
        }
    }

    fn rows(&mut self, section: &Section, row: fn(&mut Reading, &Row)) {
        for each in section.rows.iter() {
            if self.rows_read >= MAX_ROWS_READ {
                self.found.cut = true;
                return;
            }
            self.rows_read = self.rows_read.saturating_add(1);
            row(self, each);
        }
    }

    fn character(&mut self, row: &Row) {
        if let Some(cell) = row.cells.get("AsianFont") {
            self.found.asian |= away(cell);
        }
        if let Some(cell) = row.cells.get("ComplexScriptFont") {
            self.found.complex |= away(cell);
        }
        if let Some(cell) = row.cells.get("LangID") {
            self.tag(cell.value.as_ref().map_or("", |v| v.text()));
        }
    }

    fn paragraph(&mut self, row: &Row) {
        if let Some(cell) = row.cells.get("Flags") {
            self.found.rtl |= away(cell);
        }
    }

    /// The letters of the shape's own text, by script, within the budget.
    fn text(&mut self, shape: &Shape) {
        for part in shape.text.iter().flat_map(|text| text.parts.iter()) {
            let TextPart::Chars(chars) = part else { continue };
            for c in chars.chars() {
                if self.chars >= KINDS_BUDGET {
                    self.found.cut = true;
                    return;
                }
                self.chars = self.chars.saturating_add(1);
                let Some(script) = script_of(c) else { continue };
                match slot_of_script(script) {
                    FontSlot::Asian => self.found.asian = true,
                    FontSlot::Complex => {
                        self.found.complex = true;
                        self.found.rtl |= matches!(&script, b"Arab" | b"Hebr" | b"Syrc" | b"Thaa");
                    }
                    FontSlot::Latin => {}
                }
            }
        }
    }

    /// Notes the language a value says, when it says one and the list has room.
    fn tag(&mut self, value: &str) {
        let Some(tag) = lang::effective(Some(value), &self.document).tag().cloned() else { return };
        if self.tags.len() < MAX_DOC_LANGUAGES {
            self.tags.insert(tag);
        } else if !self.tags.contains(&tag) {
            self.found.more_tags = true;
        }
    }
}

/// Whether a cell holds something other than its default: not empty, not 0, and not the call that hands the face to the theme.
fn away(cell: &Cell) -> bool {
    let themed = matches!(&cell.formula, FormulaSlot::Local(formula) if formula.source.to_ascii_uppercase().contains("THEMEVAL"));
    !themed && cell.value.as_ref().is_some_and(|value| !matches!(value.text().trim(), "" | "0"))
}

/// What a session kept of its last reading, and which drawing and revision it is of.
#[derive(Debug, Default)]
pub(crate) struct Kept {
    of: Option<(usize, u64)>,
    held: Option<Arc<Held>>,
}

impl Kept {
    /// What was kept for the drawing at `address` in revision `revision`, if it is that.
    pub(crate) fn get(&self, address: usize, revision: u64) -> Option<Arc<Held>> {
        (self.of == Some((address, revision))).then(|| self.held.clone()).flatten()
    }

    /// Keeps `held` as the reading of the drawing at `address` in revision `revision`.
    pub(crate) fn put(&mut self, address: usize, revision: u64, held: Arc<Held>) {
        self.of = Some((address, revision));
        self.held = Some(held);
    }
}
