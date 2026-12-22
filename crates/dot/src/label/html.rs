//! HTML-like labels read as text: each cell of a table and each line is a paragraph, and the lettering is left out.

use super::sink::Sink;
use super::{Align, Form, Label};
struct Element<'a> {

/// A piece of a label.
enum Piece<'a> {
    Text(&'a str),
    Comment,
    /// What is between `<` and `>`.
    Tag(&'a str),
}
struct Pieces<'a> {
    rest: &'a str,
    fn next(&mut self) -> Option<Result<Piece<'a>, ()>> {
/// A tag's name, its attributes and whether it closes itself.
struct Tag<'a> {
    name: &'a str,
    attributes: Vec<(&'a str, &'a str)>,
    closed: bool,
impl Tag<'_> {
    fn value(&self, key: &str) -> Option<&str> {
    fn is(&self, name: &str) -> bool {
    fn align(&self, key: &str) -> Option<Align> {
/// A label as it is read.
struct Reader<'a> {
    open: Vec<Element<'a>>,
    sink: Sink,
    has_table: bool,
    label: Label,
    fn piece(&mut self, piece: &Piece<'a>) -> bool {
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
