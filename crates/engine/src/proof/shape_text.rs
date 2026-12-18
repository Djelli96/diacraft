//! The text of one shape as the spelling check reads it: paragraphs, their spans of language, and the way back to the characters of the shape.
//!
//! A shape's text is what it shows, its own and when it holds none its master's. It is split at line ends. **A field splits the word it stands in**
//! The check's text holds [`FIELD_SEPARATOR`] where a field is, and [`Paragraph::editable`] leaves it out again, so that a finding is counted in the characters that
//! `shape.set_text` counts. Each run's language is [`diacraft_doc::lang::effective`] of the `LangID` its `Character` row resolves to.

use std::collections::HashMap;

use diacraft_doc::lang::{self, Effective, Tag};
use diacraft_doc::{CellAddr, Resolver, RowKey, ShapeRef, SheetRef, TextPart};
use diacraft_proof::{FIELD_SEPARATOR, MAX_TEXT_CHARS_CHECKED, Span};

use super::passed::Place;
use crate::draw::shown_parts_with;

/// One paragraph of a shape's text.
pub(crate) struct Paragraph {
    /// The characters of the paragraph, with [`FIELD_SEPARATOR`] where a field stands.
    pub text: String,
    /// The language of each stretch of `text`, counted in its characters.
    pub spans: Vec<Span>,
    /// The character of the shape's editable text the paragraph starts at.
    start: usize,
    /// The characters of `text` that stand for a field, ascending.
    fields: Vec<usize>,
}

impl Paragraph {
    /// The character of the shape's editable text that character `at` of [`Paragraph::text`] is (or, for the end of a range, the one it ends before).
    pub(crate) fn editable(&self, at: usize) -> usize {
        self.start.saturating_add(at).saturating_sub(self.fields.partition_point(|&field| field < at))
    }
}

/// The text of one shape.
pub(crate) struct ShapeText {
    pub paragraphs: Vec<Paragraph>,
    /// The text was longer than [`MAX_TEXT_CHARS_CHECKED`] characters and the rest was not read.
    pub cut: bool,
    /// The bytes of the paragraphs' text.
    pub bytes: u64,
    /// Where the shape is, when the check knows it: the places Ignore passed over are of shapes.
    pub place: Option<Place>,
}

impl ShapeText {
    /// The text as the shape at `place` holds it.
    pub(crate) fn at(mut self, place: Place) -> ShapeText {
        self.place = Some(place);
        self
    }
}

/// What is being built.
#[derive(Default)]
struct Builder {
    paragraphs: Vec<Paragraph>,
    text: String,
    spans: Vec<Span>,
    fields: Vec<usize>,
    /// Characters of `text` so far.
    chars: usize,
    /// The editable character the open paragraph starts at, and the next editable one.
    start: usize,
    editable: usize,
    bytes: u64,
}

impl Builder {
    fn put(&mut self, c: char, language: &Effective) {
        self.text.push(c);
        let at = self.chars;
        self.chars = self.chars.saturating_add(1);
        match self.spans.last_mut() {
            Some(span) if span.range.end == at && span.language == *language => span.range.end = self.chars,
            _ => self.spans.push(Span { range: at..self.chars, language: language.clone() }),
        }
    }

    /// A character of the shape's own text: a line end closes the paragraph.
    fn character(&mut self, c: char, language: &Effective) {
        if c == '\n' {
            self.editable = self.editable.saturating_add(1);
            self.close();
        } else {
            self.put(c, language);
            self.editable = self.editable.saturating_add(1);
        }
    }

    /// A field: a separator that is no character of the shape's editable text.
    fn field(&mut self, language: &Effective) {
        self.fields.push(self.chars);
        self.put(FIELD_SEPARATOR, language);
    }

    fn close(&mut self) {
        if !self.text.is_empty() {
            self.bytes = self.bytes.saturating_add(self.text.len() as u64);
            self.paragraphs.push(Paragraph {
                text: std::mem::take(&mut self.text),
                spans: std::mem::take(&mut self.spans),
                start: self.start,
                fields: std::mem::take(&mut self.fields),
            });
        }
        self.text.clear();
        self.spans.clear();
        self.fields.clear();
        self.chars = 0;
        self.start = self.editable;
    }
}

/// The text of the shape at `at`, in a drawing whose language is `document`.
pub(crate) fn read(res: &Resolver<'_>, at: &ShapeRef, document: &Tag) -> ShapeText {
    let parts = shown_parts_with(res, at);
    let sheet = SheetRef::Shape(at.clone());
    let mut languages: HashMap<u32, Effective> = HashMap::new();
    let mut language_of = |row: u32| {
        languages
            .entry(row)
            .or_insert_with(|| {
                let cell = CellAddr::in_row("Character", None, RowKey::Ix(row), "LangID");
                lang::effective(lang::saved_value(res, &sheet, &cell), document)
            })
            .clone()
    };
    let mut builder = Builder::default();
    let mut row = 0;
    let mut cut = false;
    'parts: for part in parts.iter() {
        match part {
            TextPart::Cp(next) => row = *next,
            TextPart::Chars(chars) => {
                let language = language_of(row);
                for c in chars.chars() {
                    if builder.editable >= MAX_TEXT_CHARS_CHECKED {
                        cut = true;
                        break 'parts;
                    }
                    builder.character(c, &language);
                }
            }
            TextPart::Fld { .. } => builder.field(&language_of(row)),
            _ => {}
        }
    }
    builder.close();
    ShapeText { paragraphs: builder.paragraphs, cut, bytes: builder.bytes, place: None }
}

/// The text of a program's own `text` in the languages of `spans` (ranges of its characters, ascending and apart): what no span covers is in no language.
pub(crate) fn from_spans(text: &str, spans: &[Span]) -> ShapeText {
    let mut builder = Builder::default();
    let mut next = 0;
    let none = Effective::None;
    let mut cut = false;
    for (at, c) in text.chars().enumerate() {
        if at >= MAX_TEXT_CHARS_CHECKED {
            cut = true;
            break;
        }
        while spans.get(next).is_some_and(|span| span.range.end <= at) {
            next += 1;
        }
        let language = spans.get(next).filter(|span| span.range.start <= at).map_or(&none, |span| &span.language);
        builder.character(c, language);
    }
    builder.close();
    ShapeText { paragraphs: builder.paragraphs, cut, bytes: builder.bytes, place: None }
}

#[cfg(test)]
mod tests;
