//! Why a file is refused, in words.

use std::fmt;

/// What kind of trouble a refusal is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// The file is no DOT graph: it does not start with `graph`, `digraph` or `strict`, or it is no text.
    NotDot,
    /// The text breaks the grammar.
    Syntax,
    /// A limit of the reader is passed.
    TooLarge,
    /// There is not enough memory left for the graph.
    OutOfMemory,
}

/// A refusal: the line it was met at, counted from 1, and the reason. The words hold no text of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub line: usize,
    pub words: String,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "line {}: {}", self.line, self.words)
    }
}

impl std::error::Error for Error {}

/// A refusal before its place is known as a line: the byte it was met at.
#[derive(Debug)]
pub(crate) struct Refusal {
    pub kind: ErrorKind,
    pub at: usize,
    pub words: String,
}

impl Refusal {
    pub(crate) fn syntax(at: usize, words: &str) -> Refusal {
        Refusal { kind: ErrorKind::Syntax, at, words: words.to_owned() }
    }

    pub(crate) fn too_large(at: usize, words: String) -> Refusal {
        Refusal { kind: ErrorKind::TooLarge, at, words }
    }

    /// The refusal with its line in `source`.
    pub(crate) fn placed(self, source: &[u8]) -> Error {
        Error { kind: self.kind, line: line_of(source, self.at), words: self.words }
    }
}

/// The line byte `at` of `source` is on, from 1: a line ends at LF, at CR LF or at a CR alone.
fn line_of(source: &[u8], at: usize) -> usize {
    let before = source.get(..at.min(source.len())).unwrap_or(source);
    let mut line = 1_usize;
    let mut bytes = before.iter().peekable();
    while let Some(byte) = bytes.next() {
        match byte {
            b'\r' => {
                bytes.next_if_eq(&&b'\n');
                line = line.saturating_add(1);
            }
            b'\n' => line = line.saturating_add(1),
            _ => {}
        }
    }
    line
}

#[cfg(test)]
mod tests;
