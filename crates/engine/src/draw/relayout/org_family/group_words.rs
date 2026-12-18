//! A word typed on a position's own text, taken off it and put in the place of a field of another card's own text.
//!
//! The ten families show the title in the group's own text, as a field of its data; the name on a member. A title or name of more than one line is not the position's data
//! (keep one line), so a change of family carries it as typed: off the old home, and onto the new one, in place of the field that shows the word there
//! and beside any other field of that text (Spacious's department). From one group's text to another's the marks of the words (`Cp`, `Pp`, `Tp`) go with them, as the position keeps
//! its own `Character`, `Paragraph` and `Tabs` rows through the change; onto a member they are left, the rows being another shape's.

use std::sync::Arc;

use diacraft_doc::{Document, Resolver, ShapeRef, SheetRef, Text, TextPart};

use super::{MAX_LINE_CHARS, chars_of, fields_only};
use crate::draw::relayout::org_group::{self, Role, data_words, field_role_at};
use crate::draw::{Problem, shape_mut};
use crate::stencil::MasterSpec;
use crate::stencil::hooks::{self, Look};

/// Where the new card shows a word that stood on the position's own text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    /// On the new card's own text too: the words keep their marks, which name rows the position keeps.
    Group,
    /// On a member of the new card (a Compact card's lines): the words go as plain characters, the member's rows being its own.
    Member,
}

impl Target {
    /// Where the card of `spec` shows the title.
    pub(super) fn of(spec: &MasterSpec) -> Target {
        if hooks::family_of(spec).is_some_and(|(look, _)| look == Look::Compact) { Target::Member } else { Target::Group }
    }
}

/// The words of a plain text of `words`: no format marks and no fields.
pub(super) fn plain(words: &str) -> Text {
    Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }
}

/// Whether `c` ends a line.
fn is_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// Whether `parts` hold characters other than line breaks.
fn has_words(parts: &[TextPart]) -> bool {
    parts.iter().any(|part| matches!(part, TextPart::Chars(chars) if chars.chars().any(|c| !is_break(c))))
}

/// `parts` without the one line break that closes their last characters.
fn drop_closing_break(parts: &mut Vec<TextPart>) {
    let Some(last) = parts.iter().rposition(|part| matches!(part, TextPart::Chars(_))) else { return };
    let kept = match parts.get(last) {
        Some(TextPart::Chars(chars)) => chars.strip_suffix(is_break).map(str::to_owned),
        _ => None,
    };
    let Some(kept) = kept else { return };
    if kept.is_empty() {
        parts.remove(last);
    } else if let Some(part) = parts.get_mut(last) {
        *part = TextPart::Chars(Arc::from(kept.as_str()));
    }
}

/// The word `role` a person typed on the position `at`'s own text that its data does not hold, for the card that shows it at `target`: for the title of the ten families, whose home is
/// the group. A field that shows another word closes the words (Spacious's department): they are what stands before it, less the line break that parts them from it. `None` where the
/// word's home is a member (its text is [`super::typed_word`]'s), where the one text holds both words (not told apart), where the words are fields alone, or where characters stand after
/// that field and the new card keeps its own text: the text is left as typed. Onto a member those characters have no place and go with the old text.
pub(super) fn typed(doc: &Document, at: &ShapeRef, role: Role, target: Target) -> Option<Text> {
    let homes = org_group::text_homes(doc, at);
    let (home, other) = match role {
        Role::Name => (&homes.name, &homes.title),
        Role::Title => (&homes.title, &homes.name),
    };
    if home.at != *at || other.at == *at {
        return None;
    }
    let text = doc.shape(at)?.text.as_deref()?;
    if text.parts.len() > org_group::MAX_TEXT_PARTS {
        return None;
    }
    let resolver = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let foreign = text.parts.iter().position(|part| matches!(part, TextPart::Fld { ix, .. } if field_role_at(&resolver, &sheet, *ix) != Some(role)));
    let (before, after) = text.parts.split_at(foreign.unwrap_or(text.parts.len()));
    if target == Target::Group && has_words(after) {
        return None;
    }
    let mut own: Vec<TextPart> =
        before.iter().filter(|part| matches!(part, TextPart::Chars(_) | TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_))).cloned().collect();
    if foreign.is_some() {
        drop_closing_break(&mut own);
    }
    let own = Text { parts: own, ..Text::default() };
    if fields_only(&own) {
        return None;
    }
    let words = chars_of(&own);
    (words != data_words(doc, at, role)).then(|| if target == Target::Member { plain(&words) } else { own })
}

/// Which of the three kinds of mark `part` is, if it is one.
fn slot(part: &TextPart) -> Option<usize> {
    match part {
        TextPart::Cp(_) => Some(0),
        TextPart::Pp(_) => Some(1),
        TextPart::Tp(_) => Some(2),
        _ => None,
    }
}

/// The mark of kind `slot` that names row `ix`.
fn mark(slot: usize, ix: u32) -> TextPart {
    match slot {
        0 => TextPart::Cp(ix),
        1 => TextPart::Pp(ix),
        _ => TextPart::Tp(ix),
    }
}

/// The row a mark names.
fn row_of(part: &TextPart) -> u32 {
    match part {
        TextPart::Cp(ix) | TextPart::Pp(ix) | TextPart::Tp(ix) => *ix,
        _ => 0,
    }
}

/// `parts` with `words` in place of the part `field`. Of the marks in the words, the card's own go back after them, so that what follows keeps the format it had: the character mark
/// at once, the paragraph and tab marks after the next line break.
fn splice(parts: &[TextPart], field: usize, words: &[TextPart]) -> Vec<TextPart> {
    let (head, rest) = parts.split_at(field);
    let tail = rest.get(1..).unwrap_or_default();
    // The marks in force before the field, by kind (row 0 where none stands), and the ones the words use.
    let (mut prior, mut last, mut used) = ([0_u32; 3], [None::<u32>; 3], [false; 3]);
    for part in head {
        if let Some(kind) = slot(part) {
            prior[kind] = row_of(part);
        }
    }
    for part in words {
        if let Some(kind) = slot(part) {
            (used[kind], last[kind]) = (true, Some(row_of(part)));
        }
    }
    // A mark of the card's own right before the field, of a kind the words open with, gives way to theirs.
    let opening: Vec<usize> = words.iter().map_while(slot).collect();
    let mut out: Vec<TextPart> = head.to_vec();
    while out.last().and_then(slot).is_some_and(|kind| opening.contains(&kind)) {
        out.pop();
    }
    out.extend_from_slice(words);
    let back = |kind: usize| used[kind] && last[kind] != Some(prior[kind]);
    if back(0) && !tail.is_empty() {
        out.push(mark(0, prior[0]));
    }
    let line_end = tail.iter().position(|part| matches!(part, TextPart::Chars(chars) if chars.chars().any(is_break)));
    for (n, part) in tail.iter().enumerate() {
        out.push(part.clone());
        if Some(n) == line_end {
            out.extend([1, 2].into_iter().filter(|kind| back(*kind)).map(|kind| mark(kind, prior[kind])));
        }
    }
    out
}

/// Puts `words` on the position `at`'s own text, in place of the field that shows the word `role`, the text's other parts kept. Nothing where the text holds no such field (a Staff card
/// has no title: the card has nowhere to show it).
pub(super) fn put(doc: &mut Document, page: u32, at: &ShapeRef, role: Role, words: &Text) -> Result<(), Problem> {
    let Some(text) = doc.shape(at).and_then(|shape| shape.text.as_deref()) else { return Ok(()) };
    let resolver = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let field = text
        .parts
        .iter()
        .take(org_group::MAX_TEXT_PARTS)
        .position(|part| matches!(part, TextPart::Fld { ix, .. } if field_role_at(&resolver, &sheet, *ix) == Some(role)));
    let Some(field) = field else { return Ok(()) };
    let mut made = text.clone();
    made.parts = splice(&text.parts, field, &words.parts);
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the position went away"))?;
    shape.text = Some(Arc::new(made));
    Ok(())
}

/// Refuses `words` of more than [`MAX_LINE_CHARS`] characters, which a Compact card's line cannot hold, in words that name the position `id`.
pub(super) fn fit_line(id: u32, words: &Text) -> Result<(), Problem> {
    if chars_of(words).chars().nth(MAX_LINE_CHARS).is_some() {
        return Err(Problem::bad(format!("a line of position {id} is longer than the {MAX_LINE_CHARS} characters a Compact card holds")));
    }
    Ok(())
}
