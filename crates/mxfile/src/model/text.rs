//! The text of a shape (S-R22 to S-R27): a label, plain or HTML, read into paragraphs of runs by
//! [`html`](crate::html), becomes the shape's `Text`, the rows its markers name, and the cells of its text block.
//!
//! * **The text** is the characters of the label with a line feed between paragraphs and the soft break U+2028 inside them. **A run's format is a `Character` row**: the first row, 0, is the
//!   look the cell's style gives (`Font` the first family, `Size` 0.01 inch to the px shown in `PT`, `Style` bold 1, italic 2 and underline 4, `Strikethru`, `Color`,
//!   `ColorTrans` from `textOpacity` and `opacity`), and each other format a run has is a row of its own, numbered in the order the formats first come and holding every cell (a row of 1 or more
//!   inherits nothing). Runs of one format share one row. **A paragraph's alignment is a `Paragraph` row**, the same way, with row 0 the cell's own. A marker (`cp`, `pp`) stands where a
//!   run or a paragraph is of another row than the one before; a text that uses only row 0 has none, and a text that has one has one before its first characters (the `cp` of a run comes
//!   before the `pp` of the paragraph it opens). The line feed that ends a paragraph is in the run before it.
//! * **The placeholders** of a label whose wrapper says so are [`placeholders`](super::placeholders): a property of the cell is a `fld` and a row of `Field` (`Prop.<row>`), the page's own
//!   names are fields too (`PAGENAME()`, `PAGENUMBER()`, `PAGECOUNT()`, `FILENAME()`), and the rest are copied. A field is written with the text it shows (a property's own text, a line feed included, as the evaluator reads it and the
//!   engine's refresh of a field shows it; a copy has the soft break instead), and the page count with the count so far, which [`fixups`](super::fixups) makes right when the last page is read.
//! * **The text block**: the margins (`spacing` and its four sides, 0.01 inch to the px, always written: the root style has 4 points), `VerticalAlign`, `TextBkgnd` for a
//!   shape's `labelBackgroundColor`, `HideText` for `noLabel`, and, for a shape's own box, where the block is and how wide: the box when the label wraps, the width of its text
//!   (`MAX(Width,TEXTWIDTH(TheText))`, which the engine's finish works out; the reader caches the box's) when it does not, a block of the box's size beside the shape for a label outside it,
//!   turned a quarter with its size swapped for `horizontal=0`, and a swimlane's header for a swimlane. A connector's own label and the text of a label cell are placed by the connector pass,
//!   which this writer leaves alone.
//!
//! **The budget.** A label is read by the reader of labels, which charges its bytes, tokens, runs and paragraphs; this writer charges its own pass over the runs, its scan for placeholders
//! (see `placeholders`) and the parts of the text it makes, and holds each new row of `Character` to the memory of the model **before it is made**. A text of more formats than a
//! shape's rows may name (65,536) gives the runs past them the row of the run before, and the label is counted (`drawio_label_format_dropped`).

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;

use diacraft_doc::{Cell as ModelCell, Cells, Row, Section, Text, TextPart, Value, root_text};

use super::fill::{transparency, with_alpha};
use super::fixups::What;
use super::kit::{self, Forms, angle, length, plain, put, round9, text as text_cell, value};
use super::placeholders::{Expander, Kind, Piece};
use super::{Builder, PageFacts, ShapeOut, cost, data};
use crate::cells::{Cell, CellId};
use crate::error::DrawioError;
use crate::html::{self, Align, Options, Script};
use crate::report::{Reading, Unit, page_case};
use crate::style::{Colour, HAlign, Key, Paints, Style, VAlign};
pub(super) struct Turn {
    /// The quarter turns clockwise, 0 to 3.
    pub(super) quarters: u8,
    /// The frame's `FlipX` and `FlipY`.
    pub(super) flip: (bool, bool),
    fn pin(self, (right, down): (f64, f64)) -> (f64, f64) {
    fn swaps(self) -> bool {
    fn text_quarters(self, up: bool) -> i32 {
pub(super) enum Block {
pub(super) struct TextIn<'a> {
    /// The cell whose label is the text.
    pub(super) cell: &'a Cell,
    pub(super) cid: CellId,
    /// The style the text's look is read from, and the colours it resolved to.
    pub(super) style: &'a Style,
    pub(super) paints: &'a Paints,
    pub(super) block: Block,
    /// The cell is the shape being made: the properties it has are the shape's rows.
    pub(super) own: bool,
}
struct Look {
    base: CharKey,
    align: u8,
    /// The `Flags` of a paragraph the style gives: 1 for right to left (`textDirection=rtl`, S-R40), else 0.
    flags: u8,
    fn of(style: &Style, paints: &Paints) -> Look {
    fn run(&self, fmt: &html::RunFmt) -> CharKey {
/// The rows of a kind that a text names, in the order their formats first came: row 0 is the cell's own.
struct Rows<K> {
    index: HashMap<K, u32>,
    list: Vec<K>,
}

impl<K: Clone + Eq + Hash> Rows<K> {
    fn new(base: K) -> Rows<K> {
    fn row(&mut self, key: K) -> Option<u32> {
    ModelCell::constant(value(px / 100.0)).with_unit("PT")
        ("Font", text_cell(&key.font)),
        ("Size", points(f64::from_bits(key.px))),
        ("Style", plain(f64::from(key.bits))),
        ("Color", text_cell(&hex)),
    ];
    if key.strike {
        cells.push(("Strikethru", plain(1.0)));
    }
    if key.pos != 0 {
        cells.push(("Pos", plain(f64::from(key.pos))));
    }
    let trans = f64::from_bits(key.trans);
    if trans > 0.0 {
        cells.push(("ColorTrans", plain(trans)));
    }
    text_row(ix, "Character", cells)
}
struct Parts {
    list: Vec<TextPart>,
    buf: String,
}

impl Parts {
    fn chars(&mut self, s: &str) {
    fn marker(&mut self, part: TextPart) {
        self.flush();
        self.list.push(part);
    }

    fn field(&mut self, ix: u32, shown: &str) {
    fn finish(mut self) -> Vec<TextPart> {
        self.flush();
        self.list
    }
}
struct Emit<'a> {
    parts: Parts,
    fields: Vec<Arc<Row>>,
    expander: Option<Expander<'a>>,
    props: &'a data::Props,
    page: u32,
    shape: u32,
    fn text(&mut self, b: &mut Builder, reading: &mut Reading<'_>, s: &str) -> Result<(), DrawioError> {
        let picture = text_cell(if number { "esc(0)" } else { "@" }).with_unit("STR");
        self.fields.push(kit::row(ix, None, vec![("Value", cell), ("Format", picture), ("Type", plain(kind_type))]));
pub(super) fn write(
    let mut cells: Vec<(&str, ModelCell)> = vec![("HorzAlign", plain(f64::from(key.align)))];
    if key.flags != 0 {
        cells.push(("Flags", plain(f64::from(key.flags))));
    kit::row(u32::try_from(ix).unwrap_or(u32::MAX), None, own.into_iter().chain(rest).collect())
        put(cells, name, length(round9(px / 100.0)));
    }
    put(cells, "VerticalAlign", plain(f64::from(valign(style.vertical_align()))));
    if let (Some(c), true) = (paints.label_background, block != Block::Connector) {
        put(cells, "TextBkgnd", text_cell(&format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)));
        if c.a < 255 {
            put(cells, "TextBkgndTrans", plain(round9(1.0 - f64::from(c.a) / 255.0)));
        }
    }
    if style.flag(Key::NoLabel) {
        put(cells, "HideText", plain(1.0));
pub(super) fn label_in_box(style: &Style) -> bool {
        return Ok(length(0.0));
/// The text block of a shape's own box, in the frame `turn` says: the block is as it is in the cell's box on the page, so a flip of the frame does not move it (the owner's
/// ruling (a)) and a frame turned by `direction` carries it level.
        put(cells, "TxtAngle", angle(f64::from(quarters) * std::f64::consts::FRAC_PI_2));
        put(cells, "TxtWidth", forms.length(&width, across)?);
    }
    if outside || turned || turn.swaps() {
        put(cells, "TxtHeight", forms.length(down_name, down)?);
        put(cells, "TxtPinX", pin_cell(forms, "Width", x, frame_w)?);
        put(cells, "TxtPinY", pin_cell(forms, "Height", y, frame_h)?);
        put(cells, "TxtLocPinX", forms.length("TxtWidth*0.5", across * 0.5)?);
        put(cells, "TxtLocPinY", forms.length("TxtHeight*0.5", down * 0.5)?);
                put(cells, cell, pin_cell(forms, name, share, side)?);
        put(cells, "TxtLocPinX", if right < 0.0 { length(0.0) } else { forms.length("TxtWidth", w)? });
    put(cells, "TxtWidth", forms.length(width, across)?);
    put(cells, "TxtHeight", length(s));
    if turned {
        put(cells, "TxtPinX", length(round9(s * 0.5)));
        put(cells, "TxtPinY", forms.length("Height*0.5", h * 0.5)?);
    } else {
        put(cells, "TxtPinX", forms.length("Width*0.5", w * 0.5)?);
        put(cells, "TxtPinY", forms.length(&format!("Height-{}", value(s * 0.5).text()), round9(h - s * 0.5))?);
    }
    put(cells, "TxtLocPinX", forms.length("TxtWidth*0.5", across * 0.5)?);
    put(cells, "TxtLocPinY", forms.length("TxtHeight*0.5", s * 0.5)?);
    Ok(())
}

#[cfg(test)]
mod tests {
}
