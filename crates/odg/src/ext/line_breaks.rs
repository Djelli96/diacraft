//! **Where a line of a text ends**: at a line feed, at a carriage return, and at the two together, which are one end. Every writer of a shape's text into an `.odg`
//! asks here, so that a new file and a save into a file give a text the same paragraphs.

/// The breaks of a text that comes in parts.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LineBreaks {
    /// The last character read was a carriage return: a line feed that comes next is the rest of its break.
    after_a_return: bool,
}

/// One line break of a text, by where it stands in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LineBreak {
    /// The bytes before it.
    pub at: usize,
    /// The first byte past it.
    pub end: usize,
    /// It is a carriage return, with its line feed or alone.
    pub carriage: bool,
}

impl LineBreaks {
    /// `part` without the line feed that ends a break the part before it began. A part with no character changes nothing.
    pub(crate) fn rest_of<'t>(&mut self, part: &'t str) -> &'t str {
        if part.is_empty() {
            return part;
        }
        let rest = if self.after_a_return { part.strip_prefix('\n').unwrap_or(part) } else { part };
        self.after_a_return = part.ends_with('\r');
        rest
    }

    /// Something that is no line break and none of the parts stands here: a line feed that comes next is a break of its own.
    pub(crate) fn interrupt(&mut self) {
        self.after_a_return = false;
    }
}

/// The first line break of `text`; `None` when it holds none.
pub(crate) fn first_break(text: &str) -> Option<LineBreak> {
    let at = text.find(['\n', '\r'])?;
    let carriage = text.as_bytes().get(at) == Some(&b'\r');
    let two = carriage && text.as_bytes().get(at.saturating_add(1)) == Some(&b'\n');
    Some(LineBreak { at, end: at.saturating_add(1).saturating_add(usize::from(two)), carriage })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/line_breaks/tests.rs"]
mod tests;
