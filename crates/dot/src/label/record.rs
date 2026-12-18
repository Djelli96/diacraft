//! The labels of `record` and `Mrecord` nodes: fields with `|` between them, nested in braces, each with an optional port.

use super::escape::{Names, expand};
use super::sink::Sink;
use super::{Form, Label};

/// What a walk of a record meets, in reading order.
enum Part<'a> {
    Port(&'a str),
    /// A field's text, still an escaped string.
    Field(&'a str),
}

/// What the field being read has had.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Had {
    Nothing,
    Port,
    Text,
    /// Fields of its own, in braces.
    Fields,
}

/// The text of a field as it is gathered: trimmed, and each run of unescaped spaces one space.
#[derive(Default)]
struct Field {
    text: String,
    gap: Option<char>,
}

impl Field {
    fn push(&mut self, c: char) {
        self.text.extend(self.gap.take());
        self.text.push(c);
    }

    /// White space the label does not escape: a line end among it wins over spaces.
    fn space(&mut self, c: char) {
        let gap = if matches!(c, '\n' | '\r') { '\n' } else { ' ' };
        if !self.text.is_empty() && self.gap != Some('\n') {
            self.gap = Some(gap);
        }
    }

    fn end(&mut self, found: &mut dyn FnMut(Part<'_>)) {
        found(Part::Field(&self.text));
        *self = Field::default();
    }
}

/// Gives `found` each port and each field's text. → whether `text` is a record: its braces balance, and each field is a text with an optional port before it, or fields in braces.
fn walk(text: &str, found: &mut dyn FnMut(Part<'_>)) -> bool {
    let mut field = Field::default();
    let (mut had, mut depth) = (Had::Nothing, 0_usize);
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '{' if had == Had::Nothing => depth = depth.saturating_add(1),
            '}' if depth > 0 => {
                field.end(found);
                depth = depth.saturating_sub(1);
                had = Had::Fields;
            }
            '|' => {
                field.end(found);
                had = Had::Nothing;
            }
            '<' if had == Had::Nothing => {
                let Some((name, rest)) = chars.as_str().split_once('>') else { return false };
                found(Part::Port(name));
                chars = rest.chars();
                had = Had::Port;
            }
            '{' | '}' | '<' | '>' => return false,
            c if c.is_ascii_whitespace() => field.space(c),
            _ if had == Had::Fields => return false,
            '\\' => {
                had = Had::Text;
                match chars.next() {
                    Some(literal @ ('{' | '}' | '|' | '<' | '>' | ' ')) => field.push(literal),
                    Some(other) => {
                        field.push('\\');
                        field.push(other);
                    }
                    None => {}
                }
            }
            c => {
                had = Had::Text;
                field.push(c);
            }
        }
    }
    field.end(found);
    depth == 0
}

pub(super) fn read(text: &str, names: &Names<'_>) -> Label {
    let mut sink = Sink::default();
    let mut label = Label { form: Form::Record, ..Label::default() };
    if walk(text, &mut |_| {}) {
        walk(text, &mut |part| match part {
            Part::Port(name) => label.port(name),
            Part::Field(text) => {
                if !sink.is_cut() {
                    expand(text, names, &mut sink);
                    sink.end_block();
                }
            }
        });
    } else {
        expand(text, names, &mut sink);
    }
    label.filled(sink)
}
