//! Escaped strings: the names an escape stands for, and the escapes that end a line.

use super::Align;
use super::sink::Sink;

/// The names the escapes of an object stand for. One its kind does not define is empty.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Names<'a> {
    pub graph: &'a str,
    /// `\N`, of a node.
    pub node: &'a str,
    /// `\T` and `\H`, of an edge, and the operator between them in `\E`.
    pub tail: &'a str,
    pub head: &'a str,
    pub operator: &'a str,
}

/// Reads the escaped string `text` into `sink`.
pub(super) fn expand(text: &str, names: &Names<'_>, sink: &mut Sink) {
    lines(text, sink, |escaped, sink| match escaped {
        Some('N') => sink.push_str(names.node),
        Some('G') => sink.push_str(names.graph),
        Some('T') => sink.push_str(names.tail),
        Some('H') => sink.push_str(names.head),
        Some('E') => [names.tail, names.operator, names.head].iter().for_each(|name| sink.push_str(name)),
        // The label itself, which a label cannot hold, and a backslash with nothing after it.
        Some('L') | None => {}
        Some(other) => sink.push(other),
    });
}

/// Reads `name`, which is shown as the label of its node, into `sink`: its lines end as those of an escaped string, and it keeps its other characters, backslashes too.
pub(super) fn show_name(name: &str, sink: &mut Sink) {
    lines(name, sink, |escaped, sink| {
        sink.push('\\');
        if let Some(other) = escaped {
            sink.push(other);
        }
    });
}

/// Reads `text` into `sink` with the escapes that end a line; `other` reads a backslash and the character after it that end none. A line end the file itself has counts as `\n`.
fn lines(text: &str, sink: &mut Sink, other: impl Fn(Option<char>, &mut Sink)) {
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if sink.is_cut() {
            return;
        }
        match c {
            '\r' => {
                chars.next_if_eq(&'\n');
                sink.end(Align::Centre);
            }
            '\n' => sink.end(Align::Centre),
            '\\' => match chars.next() {
                Some('n') => sink.end(Align::Centre),
                Some('l') => sink.end(Align::Left),
                Some('r') => sink.end(Align::Right),
                escaped => other(escaped, sink),
            },
            c => sink.push(c),
        }
    }
}
