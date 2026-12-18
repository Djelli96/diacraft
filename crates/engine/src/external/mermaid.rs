//! Pasted Mermaid flowcharts: text that has a flowchart's header is read as a file is, into a drawing of its own, and pasted as a copy of that drawing's shapes.
//!
//! The header alone claims a text: prose, a Markdown fence and another type of diagram are the text they are, and so is a header with no node after it, which can be a word of a sentence. A
//! claimed text that the reader refuses is refused, and the paste ends there.

use super::{Read, first_page};
use crate::drawiofile::what_changed;
use crate::mermaidfile;

/// The shapes of the flowchart `text` is. `None` for a text that is none, or has no node, which the caller takes as what it is.
pub(super) fn read(text: &str) -> Result<Option<Read>, String> {
    if !diacraft_mermaid::has_header(text) {
        return Ok(None);
    }
    let reservation = crate::memory::reserve_read_brief();
    let (doc, imported) = mermaidfile::read(text.as_bytes(), "", reservation.bytes()).map_err(|refusal| refusal.said_of_a_paste())?;
    if doc.first_foreground_page().is_none_or(|page| page.shapes.is_empty()) {
        return Ok(None);
    }
    first_page::shapes(&doc, what_changed(&imported), "flowchart").map(Some)
}
