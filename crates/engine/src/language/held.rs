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

/// Most shapes one reading visits, the pages' and the masters'.
const MAX_SHAPES_READ: u64 = 2_000_000;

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
    fn text(&mut self, shape: &Shape) {
    fn tag(&mut self, value: &str) {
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
