//! The walk of a label into paragraphs of runs (S-R24 to S-R27).
//!
//! [`read_html`] walks the tokens of the label with a stack of the elements that are open (at most `max_label_depth` of them, 64, each holding the format it gives its text) and
//! builds the paragraphs as the text comes: white space is collapsed as HTML collapses it, a block ends the paragraph, and a run is merged into the one before it when their formats
//! are equal. [`read_plain`] reads a label that is not HTML: its text as it stands, a line feed a line break.
//!
//! **What an element does** (S-R25's table). The formatting elements (`b` `strong` `i` `em` `u` `ins` `s` `strike` `del` `sub` `sup`, `font` with `face` `size` `color`, `span`,
//! `a`) give their text a format, and a `style` attribute on any of them adds the seven properties [`css`](super::css) reads. The blocks (`div` `p` `h1` to `h6` `li` `tr`
//! `blockquote` `pre`, and `ul` `ol` `table` and the parts of a table, which hold blocks) end the paragraph before and after, and what is empty between two blocks makes no
//! paragraph; `br` is a [`LINE_BREAK`] and `hr` ends the paragraph; a `li` starts with "• ", or with "1. ", "2. " in an `ol`; a `td` or `th` after another in its row puts a tab
//! in. What it drops: `script` and `style`, which go with their content and are not counted, `template` and `noscript` likewise; `img` `svg` `math` `iframe` `object` `embed`
//! `video` `audio` `canvas` `input` `form` `button` `select` `textarea`, which go with their content and are counted once each in `drawio_label_content_dropped`. Any other element
//! is no more than its text: its tags are not followed, so a `style` on it is not read.
//!
//! **Beyond the table, as a browser shows it** (so that a label reads as it looks): the first line feed after `<pre>` is not text; a `br` at the end of a block makes no line of its
//! own (`<div>A<br></div>` is one line, and `<div><br></div>` is an empty one); white space at the start and the end of a line, and a second space after a space, is not kept; an
//! element HTML lets a page leave open is ended where the next begins (a `p` by a block, a `li` by a `li`, a `td` by a `td`, a `tr` by a `tr`: the one at the top of the stack, no
//! more); a tag past the depth cap is not followed and its text is read as the text of the element it is in.
//!
//! **The budget.** Every pass charges its steps before it runs ([`Unit::LabelSteps`]); see the module [`html`](super).

use std::borrow::Cow;

use crate::decode::keep_char;
use crate::error::DrawioError;
use crate::report::{Reading, Unit};

use super::css::{self, Ctx};
use super::lexer::{Lexer, Tag, Tok};
use super::{Align, LINE_BREAK, Label, Link, Options, PARA_STEPS, Para, RUN_STEPS, Run, RunFmt, Script, warn};
enum El {
    B,
    Strong,
    I,
    Em,
    U,
    Ins,
    S,
    Strike,
    Del,
    Sub,
    Sup,
    Font,
    Span,
    A,
    Div,
    P,
    Heading,
    Blockquote,
    Pre,
    Ul,
    Ol,
    Li,
    Table,
    Section,
    Tr,
    Cell,
}
    fn is_block(self) -> bool {
    fn give(self, fmt: &mut RunFmt) {
struct Builder<'r, 'l, 'o> {
    keeps_end_break: bool,
    fn new(reading: &'r mut Reading<'l>, opts: &'o Options<'o>) -> Builder<'r, 'l, 'o> {
    fn flush(&mut self) -> Result<(), DrawioError> {
    fn charge(&mut self, steps: usize) -> Result<(), DrawioError> {
    fn into_label(self) -> Label {
    fn run(&mut self, text: &str) -> Result<(), DrawioError> {
    fn finish_paragraph(&mut self) {
    fn plain(&mut self, text: &str) {

/// `text` cut at `max` bytes, back to a character, with the work of reading it charged and a label past the cap noted.
fn bounded<'t>(text: &'t str, opts: &Options<'_>, reading: &mut Reading<'_>) -> Result<&'t str, DrawioError> {
    let max = reading.limits.max_label_bytes;
    let kept = if text.len() > max {
        let case = if opts.cell.is_empty() { format!("{} bytes", text.len()) } else { format!("{}: {} bytes", opts.cell, text.len()) };
        reading.note(warn::LABEL_TOO_LONG, &case);
        let mut end = max;
        while end > 0 && !text.is_char_boundary(end) {
            end -= 1;
        }
        text.get(..end).unwrap_or("")
    } else {
        text
    };
    reading.charge(Unit::LabelSteps, u64::try_from(kept.len()).unwrap_or(u64::MAX))?;
    Ok(kept)
}

/// The first text of the label between `$$` and `$$`, or between two backquotes (AsciiMath), delimiters included.
fn math_span(text: &str) -> Option<&str> {
    if let Some(open) = text.find("$$") {
        let from = open.saturating_add(2);
        if let Some(len) = text.get(from..).and_then(|rest| rest.find("$$")) {
            return text.get(open..from.saturating_add(len).saturating_add(2));
        }
    }
    let open = text.find('`')?;
    let from = open.saturating_add(1);
    let len = text.get(from..)?.find('`')?;
    text.get(open..from.saturating_add(len).saturating_add(1))
}

/// Counts the label in `drawio_math_shown_as_text` when the drawing's `math` is on and the label has text that would be typeset (S-R27).
fn note_math(label: &Label, opts: &Options<'_>, reading: &mut Reading<'_>) -> Result<(), DrawioError> {
    if !opts.math {
        return Ok(());
    }
    let text = label.text();
    reading.charge(Unit::LabelSteps, u64::try_from(text.len()).unwrap_or(u64::MAX))?;
    if let Some(span) = math_span(&text) {
        let case = if opts.cell.is_empty() { span.to_owned() } else { format!("{}: {span}", opts.cell) };
        reading.note(warn::MATH_SHOWN_AS_TEXT, &case);
    }
    Ok(())
}

/// Reads an HTML label (the cell's style holds `html=1`) into paragraphs of runs (S-R25): by its own tokenizer, with the budgets of the reader, and with nothing in it run or
/// fetched. A label past the cap of a label is cut and noted (`drawio_label_too_long`); an element that holds what DiaCraft does not show is dropped and counted
/// (`drawio_label_content_dropped`); a drawing with `math` on counts a label with text to typeset (`drawio_math_shown_as_text`).
///
/// An error is a refusal of the read's work (`drawio_too_complex`): no label is refused for what it holds.
pub fn read_html(text: &str, opts: &Options<'_>, reading: &mut Reading<'_>) -> Result<Label, DrawioError> {
    let text = bounded(text, opts, reading)?;
    let mut builder = Builder::new(reading, opts);
    builder.run(text)?;
    builder.finish_paragraph();
    builder.flush()?;
    let label = builder.into_label();
    note_math(&label, opts, reading)?;
    Ok(label)
}

/// Reads a plain label (the cell's style holds no `html=1`) as it stands (S-R26): its text, each line feed a line break, `<` and `&` and every other character themselves. The
/// cap of a label and the count of `drawio_math_shown_as_text` are as [`read_html`]'s.
pub fn read_plain(text: &str, opts: &Options<'_>, reading: &mut Reading<'_>) -> Result<Label, DrawioError> {
    let text = bounded(text, opts, reading)?;
    let mut builder = Builder::new(reading, opts);
    builder.keeps_end_break = true;
    builder.plain(text);
    builder.finish_paragraph();
    builder.flush()?;
    let label = builder.into_label();
    note_math(&label, opts, reading)?;
    Ok(label)
}
