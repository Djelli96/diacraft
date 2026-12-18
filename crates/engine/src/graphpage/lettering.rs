//! The text of a label on a shape or a connector, and how large it is.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Cell, FaceName, Section, Shape, Text, TextPart, Value};
use diacraft_fonts::FontDb;
use diacraft_text::{BlockFormat, CharFormat, ParaFormat, Run, lay_out};

use super::cells::{PER_INCH, colour, points, put};
use super::{Meter, NoMemory};
use crate::draw::UPRIGHT;
use crate::stencil::{length_formula, number_text, plain, text_row};

/// What the model holds for the rows of a label, and for each change of alignment in it, beside its characters.
const LABEL_BYTES: usize = 8_192;
const TURN_BYTES: usize = 192;

/// How a paragraph's lines stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Align {
    Left,
    Centre,
    Right,
}

impl Align {
    /// The number `HorzAlign` holds.
    fn code(self) -> u8 {
        match self {
            Align::Left => 0,
            Align::Centre => 1,
            Align::Right => 2,
        }
    }
}

/// A paragraph of a label: one line, which holds no line end.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Paragraph<'a> {
    pub(crate) align: Align,
    pub(crate) text: &'a str,
}

/// How the text of a label is set.
#[derive(Clone, Debug)]
pub(crate) struct Letters {
    /// The family the file names. `None` leaves the drawing's own.
    pub(crate) family: Option<String>,
    /// The bits of the `Style` cell.
    pub(crate) style: u8,
    /// In points.
    pub(crate) size: f64,
    pub(crate) colour: Rgba,
}

impl Letters {
    /// What the text of a new shape is measured as.
    pub(crate) const USUAL: Letters = Letters { family: None, style: 0, size: 12.0, colour: Rgba::BLACK };
}

/// The families the labels name, for the drawing's table of fonts.
pub(crate) type Families = BTreeSet<String>;

/// The drawing's table of fonts.
pub(crate) fn faces(mut all: Families, more: Families) -> Arc<Vec<FaceName>> {
    all.extend(more);
    Arc::new(all.into_iter().map(|name| FaceName { name_u: Arc::from(name), raw: Default::default(), ext: Default::default() }).collect())
}

/// Gives `shape` the text of `label`, set as `letters` says, or as the drawing sets a new shape's text when they say nothing. A label with no paragraph gives no text. Each alignment has one `Paragraph` row, which every paragraph with it uses.
pub(crate) fn write(
    shape: &mut Shape,
    label: &[Paragraph<'_>],
    letters: Option<&Letters>,
    families: &mut Families,
    meter: &mut Meter,
) -> Result<(), NoMemory> {
    if label.is_empty() {
        return Ok(());
    }
    let mut rows: Vec<Align> = Vec::new();
    let mut runs: Vec<(usize, String)> = Vec::new();
    for paragraph in label {
        let row = rows.iter().position(|align| *align == paragraph.align).unwrap_or_else(|| {
            rows.push(paragraph.align);
            rows.len() - 1
        });
        match runs.last_mut() {
            Some((last, text)) => {
                // The end of a line is a character of the paragraph it ends.
                text.push('\n');
                if *last == row { text.push_str(paragraph.text) } else { runs.push((row, paragraph.text.to_owned())) }
            }
            None => runs.push((row, paragraph.text.to_owned())),
        }
    }
    meter.charge(LABEL_BYTES.saturating_add(runs.iter().map(|(_, text)| text.len().saturating_add(TURN_BYTES)).sum()))?;
    let mut parts = Vec::with_capacity(runs.len().saturating_mul(2));
    for (place, (row, text)) in runs.into_iter().enumerate() {
        if place > 0 {
            parts.push(TextPart::Pp(u32::try_from(row).unwrap_or_default()));
        }
        parts.push(TextPart::Chars(Arc::from(text)));
    }
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    let mut paragraphs = Section::new("Paragraph", None);
    for (ix, align) in (0_u32..).zip(rows) {
        paragraphs.rows.push(text_row("Paragraph", ix, vec![("HorzAlign", plain(f64::from(align.code())))]));
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    if let Some(letters) = letters {
        let mut characters = Section::new("Character", None);
        characters.rows.push(text_row("Character", 0, character_cells(letters)));
        sheet.push_section(Arc::new(characters));
    }
    sheet.push_section(Arc::new(paragraphs));
    if let Some(family) = letters.and_then(|letters| letters.family.as_ref()).filter(|family| !families.contains(*family)) {
        families.insert(family.clone());
    }
    Ok(())
}

fn character_cells(letters: &Letters) -> Vec<(&'static str, Cell)> {
    let mut cells = Vec::with_capacity(5);
    if let Some(family) = &letters.family {
        cells.push(("Font", Cell::constant(Value::from_text(family))));
    }
    cells.extend([("Size", points(letters.size)), ("Style", plain(f64::from(letters.style))), ("Color", colour(letters.colour))]);
    if letters.colour.a < u8::MAX {
        cells.push(("ColorTrans", plain(letters.colour.transparency())));
    }
    cells
}

/// Makes the text block of `shape` never narrower than its text, so that no line of it is broken. The value is worked out with the page.
pub(crate) fn keep_lines(shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let width = sheet.cell("Width").and_then(|cell| cell.value.as_ref()).and_then(Value::number).unwrap_or_default();
    put(sheet, "TxtWidth", length_formula("MAX(Width*1,TEXTWIDTH(TheText))", width));
}

/// Stands the text of `connector` upright whichever way the connector goes, with none of its lines broken. The values are worked out with the page.
pub(crate) fn set_edge_block(connector: &mut Shape) {
    keep_lines(connector);
    let sheet = Arc::make_mut(&mut connector.sheet);
    let angle = sheet.cell("Angle").and_then(|cell| cell.value.as_ref()).and_then(Value::number).unwrap_or_default();
    put(sheet, "TxtAngle", Cell::with_formula(UPRIGHT, Some(Value::from_text(&number_text(-angle)))));
}

/// The space a label's lines have over the letters of the first and under those of the last, in sizes of the font: a line is 1.2 sizes high with its baseline three quarters down it, and
/// letters reach a quarter of a size below that.
const LINE_SPACE: f64 = 0.1;

/// The height of the letters of a label whose lines are `lines` high, in inches, in letters of `size` points.
pub(crate) fn letters_height(lines: f64, size: f64) -> f64 {
    lines - LINE_SPACE * size / PER_INCH
}

/// Most characters of all the labels that are laid out to find their size, with one for the end of each line. The labels past them are taken for text of a usual width, so that a graph of thousands of long labels opens
/// without setting every letter of them.
const MOST_MEASURED: usize = 1_000_000;

/// How wide a letter and how high a line are taken to be, in sizes of the font, for a label that is not laid out.
const USUAL_LETTER: f64 = 0.6;
const USUAL_LINE: f64 = 1.2;

/// Finds the size of labels.
pub(crate) struct Ruler {
    fonts: Arc<FontDb>,
    left: usize,
}

impl Ruler {
    /// A ruler with the faces the evaluator measures text in, or the bundled ones when none is set.
    pub(crate) fn new() -> Ruler {
        Ruler { fonts: crate::measure::measure_fonts().unwrap_or_else(|| Arc::new(FontDb::bundled())), left: MOST_MEASURED }
    }

    /// The width of the widest line of `label` and the height of its lines, in inches.
    pub(crate) fn size(&mut self, label: &[Paragraph<'_>], letters: &Letters) -> (f64, f64) {
        let size = letters.size / PER_INCH;
        let lengths = label.iter().map(|paragraph| paragraph.text.chars().count());
        let characters = lengths.clone().fold(label.len(), usize::saturating_add);
        let Some(left) = self.left.checked_sub(characters) else {
            return (lengths.max().unwrap_or(0) as f64 * size * USUAL_LETTER, label.len() as f64 * size * USUAL_LINE);
        };
        self.left = left;
        let usual = CharFormat::default();
        let font = letters.family.clone().unwrap_or(usual.font);
        let format = CharFormat { font, size, style: letters.style, ..CharFormat::default() };
        let text = label.iter().map(|paragraph| paragraph.text).collect::<Vec<_>>().join("\n");
        let laid = lay_out(&[Run::new(text, Arc::new(format), Arc::new(ParaFormat::default()))], &BlockFormat::default(), None, &self.fonts);
        (laid.size.width, laid.size.height)
    }
}

#[cfg(test)]
mod tests;
