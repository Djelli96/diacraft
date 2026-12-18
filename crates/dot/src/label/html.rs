//! HTML-like labels read as text: each cell of a table and each line is a paragraph, and the lettering is left out.

use super::sink::Sink;
use super::{Align, Form, Label};
use crate::limits::MAX_HTML_DEPTH;

/// Where text stands: in a table outside its cells white space is none of the label's.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Label,
    BetweenCells,
    Cell,
}

/// An element that is open.
#[derive(Clone, Copy)]
struct Element<'a> {
    name: &'a str,
    place: Place,
    /// How a `BR` that does not say stands: the `BALIGN` of the cell it is in.
    lines: Align,
}

/// A piece of a label.
enum Piece<'a> {
    Text(&'a str),
    Comment,
    /// What is between `<` and `>`.
    Tag(&'a str),
}

/// Cuts a label into pieces. Each call looks at the bytes of its own piece and no other.
struct Pieces<'a> {
    rest: &'a str,
}

impl<'a> Pieces<'a> {
    /// The next piece: `Err` for a `<` that nothing closes.
    fn next(&mut self) -> Option<Result<Piece<'a>, ()>> {
        if self.rest.is_empty() {
            return None;
        }
        let (piece, length) = if let Some(inside) = self.rest.strip_prefix("<!--") {
            let Some(end) = inside.find("-->") else { return Some(Err(())) };
            (Piece::Comment, end.saturating_add(7))
        } else if let Some(inside) = self.rest.strip_prefix('<') {
            let Some(end) = tag_end(inside) else { return Some(Err(())) };
            (Piece::Tag(inside.get(..end).unwrap_or_default()), end.saturating_add(2))
        } else {
            let end = self.rest.find('<').unwrap_or(self.rest.len());
            (Piece::Text(self.rest.get(..end).unwrap_or_default()), end)
        };
        self.rest = self.rest.get(length..).unwrap_or_default();
        Some(Ok(piece))
    }
}

/// Where the `>` that closes a tag stands in `inside`, the text after its `<`: the first one outside a quoted value.
fn tag_end(inside: &str) -> Option<usize> {
    let mut quote = None;
    inside.bytes().position(|byte| {
        match quote {
            Some(mark) if byte == mark => quote = None,
            None if matches!(byte, b'"' | b'\'') => quote = Some(byte),
            _ => {}
        }
        quote.is_none() && byte == b'>'
    })
}

/// A tag's name, its attributes and whether it closes itself.
struct Tag<'a> {
    name: &'a str,
    attributes: Vec<(&'a str, &'a str)>,
    closed: bool,
}

/// The tag `text` is, `None` when it is not well formed: a name, then attributes with a quoted value each.
fn tag(text: &str) -> Option<Tag<'_>> {
    let (text, closed) = text.strip_suffix('/').map_or((text, false), |text| (text, true));
    let (name, mut rest) = text.split_at(name_length(text));
    if name.is_empty() {
        return None;
    }
    let mut attributes = Vec::new();
    loop {
        let trimmed = rest.trim_ascii_start();
        if trimmed.is_empty() {
            return Some(Tag { name, attributes, closed });
        }
        if trimmed.len() == rest.len() {
            return None;
        }
        let (key, after) = trimmed.split_at(name_length(trimmed));
        let value = after.trim_ascii_start().strip_prefix('=')?.trim_ascii_start();
        let mark = value.chars().next().filter(|c| !key.is_empty() && matches!(c, '"' | '\''))?;
        let (value, after) = value.get(1..)?.split_once(mark)?;
        attributes.push((key, value));
        rest = after;
    }
}

fn name_length(text: &str) -> usize {
    text.find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | ':' | '.'))).unwrap_or(text.len())
}

impl Tag<'_> {
    fn value(&self, key: &str) -> Option<&str> {
        self.attributes.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)).map(|(_, value)| *value)
    }

    fn is(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name)
    }

    /// The value of `key` as an alignment.
    fn align(&self, key: &str) -> Option<Align> {
        match self.value(key)? {
            value if value.eq_ignore_ascii_case("left") => Some(Align::Left),
            value if value.eq_ignore_ascii_case("right") => Some(Align::Right),
            value if value.eq_ignore_ascii_case("center") => Some(Align::Centre),
            _ => None,
        }
    }
}

/// A label as it is read.
struct Reader<'a> {
    open: Vec<Element<'a>>,
    sink: Sink,
    has_table: bool,
    label: Label,
}

impl<'a> Reader<'a> {
    fn here(&self) -> Element<'a> {
        self.open.last().copied().unwrap_or(Element { name: "", place: Place::Label, lines: Align::Centre })
    }

    fn text(&mut self, text: &str) {
        if self.here().place == Place::BetweenCells && text.trim().is_empty() {
            return;
        }
        for c in text.chars().filter(|c| !matches!(c, '\t' | '\n' | '\r' | '\u{B}' | '\u{C}')) {
            if self.sink.is_cut() {
                return;
            }
            self.sink.push(c);
        }
    }

    /// Opens an element. → whether the label is still one: not past the depth that is followed.
    fn open(&mut self, tag: &Tag<'a>) -> bool {
        let mut element = Element { name: tag.name, ..self.here() };
        if tag.is("table") {
            self.sink.end_cell();
            self.has_table = true;
            element.place = Place::BetweenCells;
        } else if tag.is("tr") {
            element.place = Place::BetweenCells;
        } else if tag.is("td") {
            self.sink.end_cell();
            element.place = Place::Cell;
            element.lines = tag.align("balign").unwrap_or_default();
        } else if tag.is("br") {
            self.sink.end(tag.align("align").unwrap_or(element.lines));
        } else if tag.is("img") {
            self.label.pictures = self.label.pictures.saturating_add(1);
        }
        if let Some(port) = tag.value("port") {
            self.label.port(port);
        }
        if tag.closed {
            self.close(element);
            return true;
        }
        self.open.push(element);
        self.open.len() <= MAX_HTML_DEPTH
    }

    /// What the end of `element` ends.
    fn close(&mut self, element: Element<'_>) {
        if ["table", "td"].iter().any(|name| element.name.eq_ignore_ascii_case(name)) {
            self.sink.end_cell();
        }
    }

    /// Reads `piece`. → whether the label is still well formed.
    fn piece(&mut self, piece: &Piece<'a>) -> bool {
        match piece {
            Piece::Comment => true,
            Piece::Text(text) => {
                self.text(text);
                true
            }
            Piece::Tag(text) => {
                if let Some(name) = text.strip_prefix('/') {
                    let Some(element) = self.open.pop().filter(|element| element.name.eq_ignore_ascii_case(name.trim_ascii_end())) else {
                        return false;
                    };
                    self.close(element);
                    return true;
                }
                tag(text).is_some_and(|tag| self.open(&tag))
            }
        }
    }
}

/// Reads the label `text`, which is what stands between its outer `<` and `>`. One that is not well formed is its text with every `<...>` taken out.
pub(super) fn read(text: &str) -> Label {
    let label = Label { form: Form::Html, looked: text.len(), ..Label::default() };
    let mut reader = Reader { open: Vec::new(), sink: Sink::default(), has_table: false, label };
    let mut pieces = Pieces { rest: text };
    let mut whole = true;
    while let Some(piece) = pieces.next() {
        whole = piece.is_ok_and(|piece| reader.piece(&piece));
        if !whole {
            break;
        }
    }
    let Reader { open, mut sink, has_table, mut label } = reader;
    if !whole || !open.is_empty() {
        let mut sink = Sink::default();
        label.looked = label.looked.saturating_add(strip(text, &mut sink));
        return label.filled(sink);
    }
    if has_table {
        sink.end_cell();
    }
    label.filled(sink)
}

/// Puts `text` without its comments and its `<...>` into `sink`. → how many bytes it looked at. A comment that nothing closes is looked for once: after that search fails, every `<!--` is
/// the start of a tag like any other.
fn strip(text: &str, sink: &mut Sink) -> usize {
    let mut looked = 0_usize;
    let mut rest = text;
    let mut comments_close = true;
    while !rest.is_empty() && !sink.is_cut() {
        let (shown, tagged) = rest.split_at(rest.find('<').unwrap_or(rest.len()));
        looked = looked.saturating_add(shown.len());
        for c in shown.chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')) {
            sink.push(c);
        }
        let comment = tagged.strip_prefix("<!--").filter(|_| comments_close);
        let after = comment.and_then(|inside| inside.split_once("-->")).map(|(_, after)| after);
        if comment.is_some() && after.is_none() {
            comments_close = false;
            looked = looked.saturating_add(tagged.len());
        }
        let after = after.or_else(|| tagged.split_once('>').map(|(_, after)| after)).unwrap_or_default();
        looked = looked.saturating_add(tagged.len().saturating_sub(after.len()));
        rest = after;
    }
    looked
}
