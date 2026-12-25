//! The paragraphs of a shape's text as it is read: characters and placeholders gathered into lines, each with the `Paragraph` and `Tabs` rows in force at its first character.

use super::Line;
use super::Piece;
use super::Segment;

pub(super) struct Builder {
    pub(super) lines: Vec<Line>,
    pub(super) segments: Vec<Segment>,
    /// The rows in force at the paragraph's first character.
    pub(super) rows: Option<(u32, u32)>,
}

impl Builder {
    pub(super) fn push(&mut self, cp: u32, rows: (u32, u32), piece: Piece) {
        self.rows.get_or_insert(rows);
        self.segments.push(Segment { cp, piece });
    }

    /// Characters: a line feed ends a paragraph, `\r\n` and `\r` read as one.
    pub(super) fn chars(&mut self, chars: &str, cp: u32, rows: (u32, u32)) {
        let text = chars.replace("\r\n", "\n").replace('\r', "\n");
        for (n, piece) in text.split('\n').enumerate() {
            if n > 0 {
                self.end(rows);
            }
            if !piece.is_empty() {
                self.push(cp, rows, Piece::Text(piece.to_owned()));
            }
        }
    }

    fn end(&mut self, rows: (u32, u32)) {
        let (pp, tp) = self.rows.take().unwrap_or(rows);
        self.lines.push(Line { pp, tp, segments: std::mem::take(&mut self.segments) });
    }

    /// The lines of the whole text. A line feed at the end of the text adds no line, so the empty line after it is none. A break
    /// after words at the end draws none either, and is not written: draw.io would show a line for it.
    pub(super) fn finish(mut self, rows: (u32, u32)) -> Vec<Line> {
        self.end(rows);
        if self.lines.len() > 1 && self.lines.last().is_some_and(|line| line.segments.is_empty()) {
            self.lines.pop();
        }
        if let Some(line) = self.lines.last_mut() {
            drop_end_break(line);
        }
        self.lines
    }
}

/// Takes the one break that ends `line` after words.
fn drop_end_break(line: &mut Line) {
    let worded = line.segments.iter().any(|segment| match &segment.piece {
        Piece::Text(text) => text.chars().any(|c| c != '\u{2028}'),
        Piece::Placeholder(_) => true,
    });
    if worded
        && let Some(Segment { piece: Piece::Text(text), .. }) = line.segments.last_mut()
        && text.ends_with('\u{2028}')
    {
        text.pop();
        if text.is_empty() {
            line.segments.pop();
        }
    }
}
