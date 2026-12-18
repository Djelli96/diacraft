//! Why a text is refused, in words.

use std::fmt;

/// What kind of trouble a refusal is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// The bytes are no UTF-8 text.
    NotText,
    /// The text is a diagram of another type, which its first word names (cut to 40 characters).
    OtherDiagram(String),
    /// The text starts as no diagram does.
    NotAFlowchart,
    /// The text is outside the syntax the reader takes.
    Syntax,
    /// A limit of the reader is passed.
    TooLarge,
}

/// A refusal: the line it was met at, counted from 1 in the text as it was given, and the reason. The reason holds no text of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    /// `None` for a refusal of the text as a whole.
    pub line: Option<usize>,
    pub words: String,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(out, "line {line}: {}", self.words),
            None => out.write_str(&self.words),
        }
    }
}

impl std::error::Error for Error {}

/// A refusal before its place is known as a line: the byte of the cleaned text it was met at.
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

    /// The refusal on `line` of the text as it was given. A limit is passed by the text as a whole.
    pub(crate) fn placed_at(self, line: u32) -> Error {
        let line = usize::try_from(line).unwrap_or(usize::MAX);
        Error { line: (self.kind != ErrorKind::TooLarge).then_some(line), kind: self.kind, words: self.words }
    }
}
