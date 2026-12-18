//! What is taken away before the parse: a byte order mark, front matter, directives and comment lines.
//!
//! [`Preface`] gives the lines that are left one at a time, so that finding a header looks at no more of a text than it needs to. [`Source`] joins them for the parser and keeps the line each
//! had in the text as it was given.

use crate::error::{Error, Refusal};
use crate::notes::{Notes, class};

/// The line that opens front matter, and the one that closes it.
fn is_fence(line: &str) -> bool {
    line.trim() == "---"
}

/// The lines of a text, each ended by LF, CR LF or a CR alone.
struct Lines<'a> {
    rest: Option<&'a str>,
    /// The number of the line given last.
    number: u32,
}

impl<'a> Iterator for Lines<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let rest = self.rest?;
        self.number = self.number.saturating_add(1);
        let Some(end) = rest.find(['\r', '\n']) else {
            self.rest = None;
            return Some(rest);
        };
        let (line, after) = rest.split_at_checked(end)?;
        self.rest = after.strip_prefix("\r\n").or_else(|| after.get(1..));
        Some(line)
    }
}

/// The lines of a text that the parser reads.
pub(crate) struct Preface<'a> {
    lines: Lines<'a>,
    is_begun: bool,
    /// The top-level keys of the front matter.
    keys: Vec<&'a str>,
    /// The first word of each directive.
    directives: Vec<&'a str>,
}

impl<'a> Preface<'a> {
    pub(crate) fn new(text: &'a str) -> Preface<'a> {
        let lines = Lines { rest: Some(text.strip_prefix('\u{feff}').unwrap_or(text)), number: 0 };
        Preface { lines, is_begun: false, keys: Vec::new(), directives: Vec::new() }
    }

    /// The next line that is not taken away, and its number from 1.
    pub(crate) fn next_line(&mut self) -> Result<Option<(&'a str, u32)>, Error> {
        loop {
            let Some(mut line) = self.lines.next() else { return Ok(None) };
            if !std::mem::replace(&mut self.is_begun, true) && is_fence(line) {
                self.front_matter()?;
                continue;
            }
            let mut held_directive = false;
            while let Some(directive) = line.trim_start().strip_prefix("%%{") {
                line = self.directive(directive)?;
                held_directive = true;
            }
            let is_comment = line.trim_start().starts_with("%%");
            if !is_comment && !(held_directive && line.trim().is_empty()) {
                return Ok(Some((line, self.lines.number)));
            }
        }
    }

    /// Passes front matter whose first line was taken, and keeps its top-level keys. Its YAML is not read.
    fn front_matter(&mut self) -> Result<(), Error> {
        let opened = self.lines.number;
        for line in self.lines.by_ref() {
            if is_fence(line) {
                return Ok(());
            }
            let key = line.split_once(':').map(|(key, _)| key.trim_end());
            if let Some(key) = key.filter(|key| !key.is_empty() && !key.starts_with([' ', '\t', '#', '-'])) {
                self.keys.push(key);
            }
        }
        Err(refused(opened, "the front matter that starts with three dashes is not closed by another line of three dashes"))
    }

    /// Passes a directive that `start` is the rest of the first line of. → what follows it on its last line.
    fn directive(&mut self, start: &'a str) -> Result<&'a str, Error> {
        let opened = self.lines.number;
        let mut word = "";
        let mut line = start;
        loop {
            if word.is_empty() {
                let words = line.trim_start();
                word = words.get(..words.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(words.len())).unwrap_or_default();
            }
            if let Some((_, after)) = line.split_once("}%%") {
                self.directives.push(word);
                return Ok(after);
            }
            line = self.lines.next().ok_or_else(|| refused(opened, "a directive that starts with %%{ is not closed by }%%"))?;
        }
    }
}

fn refused(line: u32, words: &str) -> Error {
    Refusal::syntax(0, words).placed_at(line)
}

/// The text the parser reads: the header's line and what follows it, with one LF for each line end.
pub(crate) struct Source<'a> {
    pub(crate) text: String,
    /// The number in the given text of each line of `text`.
    lines: Vec<u32>,
    preface: Preface<'a>,
}

impl<'a> Source<'a> {
    pub(crate) fn of(text: &'a str) -> Result<Source<'a>, Error> {
        let mut preface = Preface::new(text);
        let mut source = String::with_capacity(text.len().saturating_add(1));
        let mut lines = Vec::new();
        while let Some((line, number)) = preface.next_line()? {
            if lines.is_empty() && line.trim().is_empty() {
                continue;
            }
            source.push_str(line);
            source.push('\n');
            lines.push(number);
        }
        Ok(Source { text: source, lines, preface })
    }

    /// The line that should be the header.
    pub(crate) fn first_line(&self) -> &str {
        self.text.split('\n').next().unwrap_or_default()
    }

    /// `refusal` with its line in the given text.
    pub(crate) fn placed(&self, refusal: Refusal) -> Error {
        let before = self.text.as_bytes().get(..refusal.at).unwrap_or(self.text.as_bytes());
        let at = before.iter().filter(|byte| **byte == b'\n').count();
        refusal.placed_at(self.lines.get(at).or(self.lines.last()).copied().unwrap_or(1))
    }

    /// Counts what was taken away: a key of the front matter and a directive each once.
    pub(crate) fn count(&self, notes: &mut Notes) {
        self.preface.keys.iter().for_each(|key| notes.add(class::CONFIG_IGNORED, key));
        self.preface.directives.iter().for_each(|word| notes.add(class::DIRECTIVE_IGNORED, word));
    }
}

#[cfg(test)]
mod tests;
