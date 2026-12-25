//! Changes of a part in place: every byte that no change names is the part's own.

use diacraft_container::ContainerError;

use crate::{Limits, OdgError};

/// The texts put in place of spans of a part.
#[derive(Debug)]
pub(super) struct Edits {
    all: Vec<((usize, usize), String)>,
    /// How many bytes the part may have with the changes made, and how many it has.
    most: u64,
    made: u64,
    /// The part would have had more on the way.
    over: bool,
}

impl Edits {
    /// None yet, of `part`, which may grow to what a part of a file may be.
    pub(super) fn of(part: &[u8], limits: &Limits) -> Edits {
        Edits { all: Vec::new(), most: limits.container.max_part_bytes, made: part.len() as u64, over: false }
    }

    /// Puts `text` in place of the bytes of `span`, or before the byte of an empty one. Past the most the part may be, no text is kept.
    pub(super) fn put(&mut self, span: (usize, usize), text: String) {
        self.made = self.made.saturating_add(text.len() as u64).saturating_sub(span.1.saturating_sub(span.0) as u64);
        self.over |= self.made > self.most;
        if !self.over {
            self.all.push((span, text));
        }
    }

    /// The part with the changes made, `None` when there are none.
    pub(super) fn apply(mut self, part: &[u8]) -> Result<Option<Vec<u8>>, OdgError> {
        if self.over {
            return Err(OdgError::Container(ContainerError::PartTooLarge { name: "a drawing with a scale".to_owned(), limit: self.most }));
        }
        if self.all.is_empty() {
            return Ok(None);
        }
        self.all.sort_by_key(|(span, _)| *span);
        let more: usize = self.all.iter().map(|(_, text)| text.len()).sum();
        let mut out = Vec::new();
        out.try_reserve_exact(part.len().saturating_add(more))
            .map_err(|_| OdgError::from(ContainerError::OutOfMemory { what: "a drawing with a scale".to_owned() }))?;
        let mut at = 0;
        for ((start, end), text) in &self.all {
            out.extend_from_slice(part.get(at..*start).unwrap_or_default());
            out.extend_from_slice(text.as_bytes());
            at = *end;
        }
        out.extend_from_slice(part.get(at..).unwrap_or_default());
        Ok(Some(out))
    }
}
