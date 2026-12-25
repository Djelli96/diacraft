//! The attributes of the tags of a part, no more of them and none longer than the read of the part takes.

use diacraft_container::xml::scan::{AttrSpan, Tag, tag_attributes};
use diacraft_container::{XmlError, XmlLimits};

/// The attributes of the tag looked at, and how many the part had until then.
#[derive(Debug)]
pub(super) struct Attributes<'l> {
    limits: &'l XmlLimits,
    seen: usize,
    pub(super) of_tag: Vec<AttrSpan>,
}

impl<'l> Attributes<'l> {
    pub(super) fn new(limits: &'l XmlLimits) -> Attributes<'l> {
        Attributes { limits, seen: 0, of_tag: Vec::new() }
    }

    /// Goes to the start tag `tag` of `part`. `false` for a tag that is not as a well-formed one is written, which the read of the part refuses.
    pub(super) fn enter(&mut self, part: &[u8], tag: &Tag<'_>) -> Result<bool, XmlError> {
        self.of_tag.clear();
        let room = self.limits.max_nodes.saturating_sub(self.seen);
        // Each attribute has a sign of its own, so the list never holds more than there is room for.
        let signs = part.get(tag.start..tag.end).unwrap_or_default().iter().filter(|byte| **byte == b'=').count();
        if signs > room {
            return Err(XmlError::TooManyNodes { limit: self.limits.max_nodes });
        }
        if tag_attributes(part, tag.start, tag.end, &mut self.of_tag).is_none() {
            return Ok(false);
        }
        self.seen = self.seen.saturating_add(self.of_tag.len());
        let limit = self.limits.max_attr_bytes;
        let long = |(start, end): (usize, usize)| end.saturating_sub(start) > limit;
        if self.of_tag.iter().any(|attr| long(attr.name) || long(attr.value)) {
            return Err(XmlError::AttributeTooLarge { limit });
        }
        Ok(true)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/paper/attributes/tests.rs"]
mod tests;
