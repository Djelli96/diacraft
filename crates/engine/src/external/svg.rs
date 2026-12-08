//! Pasted SVG (the owner's ruling that a pasted SVG becomes editable shapes): the shapes of the SVG reader (`diacraft_svg::read`,
//! CLIP.SVG), taken as a copy of the shapes of a drawing of its own in the shapes format, so that a paste brings them as it brings another drawing's
//! An SVG that is not one, or draws nothing, lets the next format be tried. **Content with no editable mapping passes it over**
//! ([`Read::Skipped`]): the next format, such as the picture a program offers beside it, is tried, and the reader's words are said only
//! when nothing is pasted. **A broken file and one past a budget end the paste**, with the reader's words: they are never replaced by the picture beside
//! them.

use std::sync::Arc;

use diacraft_svg::read::{Limits, ReadError, read as read_svg};

use super::{Content, External, Read};

pub(super) fn read(bytes: &[u8]) -> Result<Read, String> {
    let selection = match read_svg(bytes, &Limits::default()) {
        Ok(selection) => selection,
        Err(ReadError::NotSvg | ReadError::Empty) => return Ok(Read::Nothing(None)),
        Err(why @ ReadError::Unsupported { .. }) => return Ok(Read::Skipped(format!("the SVG cannot be pasted. {why}"))),
        Err(why) => return Err(format!("the SVG cannot be pasted. {why}")),
    };
    let refused = |why: String| format!("the SVG cannot be pasted: {why}");
    let copy = crate::draw::copy_shapes(&selection.document, selection.page, &selection.ids).map_err(|problem| refused(problem.message))?;
    let fragment = copy.to_fragment().map_err(|problem| refused(problem.message))?;
    let notes = selection.notes.iter().map(|note| note.kind.words().to_owned()).collect();
    Ok(Read::Content(Box::new(External { content: Content::Shapes(Arc::from(fragment)), notes })))
}
