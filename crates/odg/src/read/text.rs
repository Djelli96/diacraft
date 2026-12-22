//! A shape's text.
//!
//! * **Paragraphs and runs**: each `text:p` (and `text:h`) is a paragraph. A paragraph's own properties are those
//!   its `text:style-name` style sets itself; a run's are those its `text:span`'s text style sets itself, with its paragraph's character
//!   properties. Each distinct set of what a paragraph's chain resolves is one `Paragraph` row, and each distinct set of what a run's chain
//!   resolves one `Character` row, numbered from 0 in order of first use. Row 0 holds the own properties' cells and leaves the rest to the
//!   shape's links; a row of `IX` 1 or more holds every cell its chain resolves, the size always, since in the model it inherits by
//!   `IX` through a style row that does not exist. A span's chain is flattened with the enclosing ones into one layer, so a span nested
//!   deep costs what one alone does. A `pp` marker opens each paragraph whose row differs from the one before, and a `cp` marker
//!   each run whose row differs; at the start, the row before is row 0 when row 0 holds no cells of its own (text with no marker uses row 0),
//!   and none when it holds some, so a first row with cells is opened by its marker. `cp` comes before `pp` where both open one place.
//! * **White space**: in a paragraph, runs of white space characters collapse to one space, and a leading run goes. A run at the
//!   paragraph's end goes only when it lays the file out, that is, when it holds a tab, a line feed or a carriage return (the indentation
//!   before an end tag); a run of spaces alone there is a space of the text, as LibreOffice reads it. `text:s` stands
//!   for `text:c` spaces (one when absent), `text:tab` for U+0009 and `text:line-break` for U+2028. Paragraphs are joined by U+000A, and a
//!   single empty paragraph is empty text (no text and no rows).
//! * **Lists**: a `text:list` whose list style's level is a bullet level makes its items' paragraphs bulleted (`Bullet`, `BulletStr`,
//!   `BulletFont`, `BulletFontSize`, `IndLeft`, `IndFirst` in the paragraph's own set); a numbered level gives no cell and is kept.
//! * **Fields**: `text:page-number`, `text:page-count`, `text:file-name`, and a `text:date` or `text:time` that is not fixed, are
//!   `Field` rows whose value is `PAGENUMBER()`, `PAGECOUNT()`, `FILENAME()` or `NOW()`, with the shown text as the cached value. Any other
//!   field reads as its shown text and is kept.
//!
//! Tab stops of a paragraph's own style are kept and not modelled: the shape's tab stops are its `Tabs` row 0 (`props.rs`).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_sort::SharedSort as _;
use diacraft_doc::{Cell, MAX_LIST_LEVELS, OdfListLevel, RawAttrs, RawElement, RawNode, Text, TextPart};
use diacraft_fonts::script::FontSlot;

use super::Reader;
use super::cells::SHORT_TEXT;
use super::names::{Attrs, Names, Ns};
use super::props::{self, Out, Serves, View};
use super::shapes::Cx;
use super::sheets;
use super::styles::{Family, Kind, ListLevel, P, Resolved, list_level};
use super::units;
use crate::error::OdgError;
/// A list the reader is in: the elements of it that no paragraph has yet taken.
struct OpenLevel {
    r.take_items(items.saturating_add(super::cost::text(bytes).div_ceil(super::ITEM_BYTES)))?;
    super::shapes::bind_locals(r, names, &mut made)?;
/// a debug build asserts that every long text a key names is one (`Reader::assert_shared_long`, which preferred a
/// type that only `StyleTexts` can make: that would change the cell type of every conversion in `props.rs`, `sheets.rs` and here, so the
/// assertion stands at the one place the address is used, which every cell of every text row passes through).
#[cfg_attr(not(debug_assertions), allow(unused_variables))]
struct Numbering {
    by_key: HashMap<String, u32>,
    rows: Vec<Vec<(&'static str, Cell)>>,
}

impl Numbering {
    /// The row of a run (or a paragraph) whose chain resolves `full`, given `base`, what the shape's own chain resolves (plan Rulings
    ///). Row 0 holds every cell `full` has that `base` does not give (the cells of the run's styles and of their parents,
    fn row(&mut self, r: &mut Reader, base: &[(&'static str, Cell)], full: Vec<(&'static str, Cell)>) -> Result<u32, OdgError> {
        r.take_items(super::cost::ROW)?;
struct Base {
enum Piece {
struct Para {
    row: u32,
    pieces: Vec<Piece>,
    odf: ParaOdf,
}

/// What reading one shape's text keeps.
struct State<'v> {
    shape_layers: &'v [(Rc<Resolved>, Serves)],
    size: f64,
    paragraphs: Numbering,
    characters: Numbering,
    fields: Vec<Cell>,
    paras: Vec<Para>,
    /// What the shape's chain resolves, worked out when the first row is made (a shape with no text costs none).
    base: Option<Rc<Base>>,
    /// Whether the text holds the frame of an object ([`TextOut::holds_object`]).
    holds_object: bool,
    /// The lists the reader is in, outermost first.
    levels: Vec<OpenLevel>,
}

fn list<'t, 's>(
        Some((_, n)) => out.push(("Bullet", super::cells::plain(f64::from(*n)))),
        None => {
            out.push(("Bullet", super::cells::plain(1.0)));
        (_, Some(l)) => out.push(("BulletFontSize", super::cells::length(l.inches, l.unit.word()))),
        out.push(("IndLeft", super::cells::length(l.inches, l.unit.word())));
    }
    if let Some(l) = level.text_indent {
        out.push(("IndFirst", super::cells::length(l.inches, l.unit.word())));
    props::character(r, &mut cx.texts, &view, &own, size, &base, FontSlot::Latin, &mut out)?;
    props::character(r, &mut cx.texts, &view, &own, Some(size), &base, slot, &mut out)?;
/// nested in many costs what one alone does (the security review's finding 3).
fn paragraph<'t, 's>(
    let style_name = super::held::named(r, cx.shared, &attrs, Ns::Text, "style-name")?;
    let own_row = content(r, names, cx, el, st, &layers, &mut run, 0)?;
        // **The spans end where the characters do**: a span, or a hyperlink, that closed after the white space that went ended one character past the paragraph's text. The
        // writer finds the file's paragraph for the model's by the stamp of its characters and where its runs lie, and passes by a paragraph whose runs end past the characters, so a
        // paragraph whose last run ended in a space was written with none of its hyperlinks (4 links in, 2 out).
    r.take_items(super::cost::TEXT_PARAGRAPH)?;
    r.take_items(st.levels.len().saturating_mul(super::cost::TEXT_LEVEL))?;
/// The pieces of a paragraph as they are read, and its white space state.
struct Run {
struct RowOf<'t> {
    ix: Option<u32>,
    el: &'t El,
}

impl<'t> RowOf<'t> {
    fn of(el: &'t El) -> RowOf<'t> {
        RowOf { ix: None, el }
    }
#[allow(clippy::too_many_arguments)]
fn content<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    el: &'t El,
    st: &mut State<'_>,
    layers: &[(Rc<Resolved>, Serves)],
    run: &mut Run,
    depth: usize,
) -> Result<Option<u32>, OdgError> {
                element(r, names, cx, child, st, layers, run, &mut row, depth)?;
                names.leave(mark);
            }
            Node::Comment(_) | Node::Pi { .. } => {}
        }
    }
    Ok(row.ix)
}

/// One element inside a paragraph. `run_cells` is the chain of the run it is in.
#[allow(clippy::too_many_arguments)]
fn element<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    child: &'t El,
    st: &mut State<'_>,
    run_cells: RunCells<'_>,
    run: &mut Run,
    row: &mut RowOf<'t>,
    depth: usize,
) -> Result<(), OdgError> {
    let layers = run_cells;
    st.holds_object |= super::shapes::frame_holds_object(names, child);
    let attrs = names.attrs(child);
    r.saw_attrs(attrs.len());
    match names.element(child) {
        (Ns::Text, "s") => {
            let ix = run_row(r, cx, st, layers, row)?;
            run.literal(ix, &" ".repeat(count));
        }
        (Ns::Text, "tab") => {
            r.take_text(1)?;
            let ix = run_row(r, cx, st, layers, row)?;
            run.literal(ix, "\t");
        }
        (Ns::Text, "line-break") => {
            r.take_text('\u{2028}'.len_utf8())?;
            let ix = run_row(r, cx, st, layers, row)?;
            run.literal(ix, "\u{2028}");
        }
        (Ns::Text, "span") => {
            if depth >= MOST_SPAN_DEPTH {
                r.keep("text_element");
                return Ok(());
            }
            let style = attrs.peek(Ns::Text, "style-name").and_then(|name| cx.set.find(r, Family::Text, name, cx.file));
            let name = super::held::named(r, cx.shared, &attrs, Ns::Text, "style-name")?;
            // The span's own conversion counts what its style keeps without a cell, once.
            own_cells(r, cx, style, layers, st.size)?;
            let inner = span_layers(r, cx, style, layers)?;
            let from = run.count;
            let opened = run.opened;
            run.opened = run.opened.saturating_add(1);
            let span_row = content(r, names, cx, child, st, &inner, run, depth + 1)?;
            r.take_items(super::cost::TEXT_RUN)?;
            // A span that has an attribute besides its style name holds its element too.
            let skip = style_attr(names, child);
            let element = if has_other_attrs(child, skip) { Some(shell(r, names, child, skip)?) } else { None };
            run.spans.push(SpanOdf { style, name, from, to: run.count, row: span_row, span: true, element, opened });
        }
        (Ns::Text, kind @ ("page-number" | "page-count" | "file-name" | "date" | "time")) => {
            let length: usize = child.children.iter().map(|n| if let Node::Text(t) | Node::CData(t) = n { t.len() } else { 0 }).sum();
            r.take_text(length.saturating_mul(2))?;
            let shown = child.text();
            let ix = run_row(r, cx, st, layers, row)?;
            let from = run.count;
            let opened = run.opened;
            run.opened = run.opened.saturating_add(1);
            match formula {
                Some(formula) => {
                    r.take_cells(1)?;
                    r.take_items(super::cost::ROW)?;
                    let field = u32::try_from(st.fields.len()).unwrap_or(u32::MAX);
                    st.fields.push(field_value(r, &attrs, kind, formula, &shown)?);
                    run.count = run.count.saturating_add(shown.chars().count());
                    run.pieces.push(Piece::Field { ix: field, shown, row: ix });
                    run.space = Space::Normal;
                    run.trailing = None;
                }
                None => {
                    r.keep("field");
                    run.literal(ix, &shown);
            r.take_items(super::cost::TEXT_RUN)?;
            let element = Some(shell(r, names, child, None)?);
            run.spans.push(SpanOdf { style: None, name: None, from, to: run.count, row: None, span: false, element, opened });
        }
        ) => {
            r.take_items(super::shapes::element_cost(child).saturating_add(1))?;
            run.pieces.push(Piece::Raw(RawNode::Element(super::shapes::raw_element_in(r, names, child)?)));
        }
        (Ns::Draw | Ns::Dr3d, _) => {
            // as a mark is (`TextPart::OdfRaw`), charged before it is made. Read as a run of the characters it holds, it came apart on a save from the model: the frame was written with nothing in
            r.take_items(super::shapes::element_cost(child).saturating_add(1))?;
            run.pieces.push(Piece::Raw(RawNode::Element(super::shapes::raw_element_in(r, names, child)?)));
            // A frame of an object anywhere in it (a text box in the frame, holding one) marks the text, as the walk into it did.
            st.holds_object |= holds_object_inside(names, child, depth);
        }
        _ => {
            // A hyperlink (`text:a`), another field or an element of another vocabulary: its text is read, the element is kept.
            r.keep("text_element");
            let from = run.count;
            let opened = run.opened;
            run.opened = run.opened.saturating_add(1);
            if depth < MOST_SPAN_DEPTH {
                content(r, names, cx, child, st, layers, run, depth + 1)?;
            r.take_items(super::cost::TEXT_RUN)?;
            let element = Some(shell(r, names, child, None)?);
            run.spans.push(SpanOdf { style: None, name: None, from, to: run.count, row: None, span: false, element, opened });
        }
    }
    Ok(())
        let found = super::shapes::frame_holds_object(names, child) || holds_object_inside(names, child, depth + 1);
        names.leave(mark);
        found
    })
}

    let mut parts: Vec<TextPart> = Vec::new();
    let empty_text = paras.iter().all(|p| p.pieces.iter().all(|piece| matches!(piece, Piece::Raw(_)))) && paras.len() <= 1;
    if empty_text {
    let first_empty = |n: &Numbering| n.rows.first().is_none_or(Vec::is_empty);
    let mut prev_pp: Option<u32> = first_empty(&paragraphs).then_some(0);
    let mut prev_cp: Option<u32> = first_empty(&characters).then_some(0);
    let mut chars = String::new();
    // Each run of characters becomes one part, its buffer let go: the pieces are moved in and dropped as they go, so the text is held at
    // most twice while it is put together.
    // Each part its place in the list and, for a run of characters, its string ([`super::cost::TEXT_PART`]); the characters were charged as they were read.
    r.take_items(parts.len().saturating_mul(super::cost::TEXT_PART))?;
#[cfg(test)]
mod tests {
    use diacraft_doc::Cell;
    use diacraft_doc::Value;

    use super::super::Reader;
    use super::SHORT_TEXT;
    use super::key_of;
    use crate::limits::Limits;
}
