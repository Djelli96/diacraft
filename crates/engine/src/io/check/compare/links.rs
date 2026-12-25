//! The links in the text of a shape that a save into the drawing's own `.odg` wrote again: which of them the file is asked for, and which it lacks.
//!
//! The markup such a drawing holds is of the text as it was read, so a link is not asked for at the place the markup has for it. **It is asked for by its element, where the text still has a place for
//! it**: where the writer's own rule ([`place_links`]) puts it, from the text at the last save to the text now. A link whose words were taken out, or are nowhere in the new text, is not asked for,
//! now or later. The places are kept for the save after ([`super::super::Rewritten`]).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Owner, RawElement, Shape, Text};
use diacraft_odg::{LinkPlace, PlacedLink, TextLink, link_of, place_links, text_links};

use super::super::class::Class;
use super::super::meter::Stop;
use super::stretches::split;
use super::{Compare, page_of_owner, text_bytes};

/// What a link of a file is known by: the attributes of its element, but for the `xml:id`, which the second part of a link that was divided has none of, and the declarations of its prefixes, which
/// the save writes only where the place lacks them.
type Known<'a> = Vec<(&'a str, &'a str)>;

impl Compare<'_> {
    /// Counts the links that the file lacks of the shape in hand, which a save into the file wrote again or put there: `before` is the drawing's, held by `owner`, and `after` the file's.
    pub(super) fn links_of_a_written_shape(&mut self, owner: Owner, before: &Shape, after: &Shape) -> Result<(), Stop> {
        let written = self.rewritten_here || self.new_here;
        let Some(splice) = self.splice.as_ref().filter(|_| written) else { return Ok(()) };
        let key = (owner, before.id);
        let was = splice.known.get(&key).copied();
        let said = page_of_owner(owner).and_then(|page| splice.said.links_left_out.get(&(page, before.id)).copied()).unwrap_or(0);
        let kept = splice.now.links.get(&key).map(Arc::clone);
        let old = was.unwrap_or(before).text.as_deref();
        if kept.is_none() && !old.is_some_and(holds_links) {
            return Ok(());
        }
        let bytes = [old, before.text.as_deref()].into_iter().flatten().map(text_bytes).fold(0usize, usize::saturating_add);
        self.step(bytes.saturating_add(runs_of(old)).saturating_add(runs_of(after.text.as_deref())))?;
        let mut steps = 0u64;
        let links = kept.unwrap_or_else(|| old.map(|text| text_links(text, &mut steps)).unwrap_or_default().into());
        let (asked, lost) = match was {
            Some(_) => moved(old, before.text.as_deref(), &links, &mut steps),
            None => (links.to_vec(), 0),
        };
        self.step(usize::try_from(steps).unwrap_or(usize::MAX))?;
        self.step(asked.iter().fold(0usize, |sum, link| sum.saturating_add(link.element.attrs.len()).saturating_add(1)))?;
        let missing = missing(&asked, after.text.as_deref());
        // The save said how many it left out: those the rule has no place for were not asked for.
        let missing = missing.saturating_sub(said.saturating_sub(lost));
        self.count(Class::Hyperlinks, u64::try_from(missing).unwrap_or(u64::MAX), || format!("{missing} links of the text are not in the file's"));
        if let Some(splice) = self.splice.as_mut() {
            splice.now.links.insert(key, asked.into());
        }
        Ok(())
    }
}

/// The links `links` of the text `old` where the text `now` has them, a link that was divided once for each part, and how many have no place because their words are not found.
fn moved(old: Option<&Text>, now: Option<&Text>, links: &[TextLink], steps: &mut u64) -> (Vec<TextLink>, usize) {
    let (old, now) = (old.map(split).unwrap_or_default(), now.map(split).unwrap_or_default());
    let characters = |text: &[super::stretches::Paragraph]| -> Vec<String> { text.iter().map(|p| p.characters.clone()).collect() };
    let (old, now) = (characters(&old), characters(&now));
    let (old, now): (Vec<&str>, Vec<&str>) = (old.iter().map(String::as_str).collect(), now.iter().map(String::as_str).collect());
    let places: Vec<LinkPlace> = links.iter().map(|link| link.at).collect();
    // (No memory for the places: none is asked for.)
    let Ok(placed) = place_links(&old, &now, &places, steps) else { return (Vec::new(), 0) };
    let (mut out, mut lost) = (Vec::new(), 0usize);
    for (link, placed) in links.iter().zip(placed) {
        match placed {
            PlacedLink::At(parts) => out.extend(parts.into_iter().map(|at| TextLink { at, element: Arc::clone(&link.element) })),
            PlacedLink::Gone => {}
            PlacedLink::Lost => lost = lost.saturating_add(1),
        }
    }
    (out, lost)
}

/// How many of the links `asked` the text `found` has none for, each of the file's standing for one.
fn missing(asked: &[TextLink], found: Option<&Text>) -> usize {
    let mut have: HashMap<Known<'_>, usize> = HashMap::new();
    let paragraphs = found.and_then(|text| text.ext.get()).map_or(&[][..], |data| data.odf.paragraphs.as_slice());
    for element in paragraphs.iter().flat_map(|paragraph| &paragraph.runs).filter_map(link_of) {
        let many = have.entry(known(element)).or_default();
        *many = many.saturating_add(1);
    }
    let mut missing = 0usize;
    for link in asked {
        match have.get_mut(&known(&link.element)).filter(|many| **many > 0) {
            Some(many) => *many = many.saturating_sub(1),
            None => missing = missing.saturating_add(1),
        }
    }
    missing
}

fn known(element: &RawElement) -> Known<'_> {
    element.attrs.iter().filter(|(name, _)| *name != "xml:id" && *name != "xmlns" && !name.starts_with("xmlns:")).collect()
}

/// Whether the markup beside a text holds a link.
fn holds_links(text: &Text) -> bool {
    text.ext.get().is_some_and(|data| data.odf.paragraphs.iter().flat_map(|paragraph| &paragraph.runs).any(|run| link_of(run).is_some()))
}

/// How many runs the markup beside a text holds.
fn runs_of(text: Option<&Text>) -> usize {
    text.and_then(|text| text.ext.get())
        .map_or(0, |data| data.odf.paragraphs.iter().fold(0usize, |sum, p| sum.saturating_add(p.runs.len()).saturating_add(1)))
}
