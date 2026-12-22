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
    /// The refusal with its line in `source`.
/// The line byte `at` of `source` is on, from 1: a line ends at LF, at CR LF or at a CR alone.
fn line_of(source: &[u8], at: usize) -> usize {
    let before = source.get(..at.min(source.len())).unwrap_or(source);
#[cfg(test)]
mod tests;
