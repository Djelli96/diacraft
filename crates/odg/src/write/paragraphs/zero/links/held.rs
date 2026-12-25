//! The links that the markup of a text holds, with where each stands among the characters the text has.

use std::sync::Arc;

use diacraft_doc::{OdfParagraph, OdfRun, RawElement, Text, local_name};

use super::place::LinkPlace;
use crate::write::runs_model::{ModelPara, characters_stamp, model_paragraphs};

/// A link of a text: where it stands, and the element round its characters (`text:a`, with its attributes as the file had them).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextLink {
    pub at: LinkPlace,
    pub element: Arc<RawElement>,
}

/// The links of `text` that its characters have still: the markup beside a text is of the paragraphs as they were read, and one whose characters are others holds a link no more. A paragraph of the
/// markup is that of the same number, or of the same number from the end. `steps` counts what is looked at.
pub fn text_links(text: &Text, steps: &mut u64) -> Vec<TextLink> {
    let mut out = Vec::new();
    let held: &[OdfParagraph] = text.ext.get().map_or(&[], |data| data.odf.paragraphs.as_slice());
    if !held.iter().any(|paragraph| paragraph.runs.iter().any(|run| link_of(run).is_some())) {
        return out;
    }
    let Ok(model) = model_paragraphs(text, steps) else { return out };
    for (number, markup) in held.iter().enumerate().filter(|(_, markup)| markup.runs.iter().any(|run| link_of(run).is_some())) {
        let counted_from_end = number.saturating_add(model.paras.len()).checked_sub(held.len());
        let fits = |at: &usize| {
            *steps = steps.saturating_add(1).saturating_add(markup.runs.len() as u64);
            model.paras.get(*at).is_some_and(|paragraph| is_of(markup, paragraph))
        };
        let Some(paragraph) = std::iter::once(number).chain(counted_from_end).find(fits) else { continue };
        for run in &markup.runs {
            if let Some(element) = link_of(run) {
                out.push(TextLink { at: LinkPlace { paragraph, from: run.from as usize, to: run.to as usize }, element: Arc::clone(element) });
            }
        }
    }
    out
}

/// The element of a run that is a link.
pub fn link_of(run: &OdfRun) -> Option<&Arc<RawElement>> {
    run.element.as_ref().filter(|element| local_name(&element.name) == "a")
}

/// Whether `markup` is that of `paragraph`: the characters are those it was read with.
fn is_of(markup: &OdfParagraph, paragraph: &ModelPara<'_>) -> bool {
    markup.runs.iter().all(|run| run.to as usize <= paragraph.count)
        && markup.characters == Some(characters_stamp(paragraph, markup.runs.iter().map(|run| (run.from, run.to))))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/paragraphs/zero/links/held/tests.rs"]
mod tests;
