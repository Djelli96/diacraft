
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

    pub(crate) fn placed(self, source: &[u8]) -> Error {
        Error { kind: self.kind, line: line_of(source, self.at), words: self.words }
    }
}

