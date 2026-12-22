//! Replace and Replace All.
//!
//! **Two steps, so that nothing is half done.** The first reads the drawing and plans every replacement: which matches of which places, what each place's new text is,
//! and which matches are left (and why: [`Why`]). It charges its work and its matches, and writes nothing. The second writes the plan, all of it, on the copy of the
//! document the command edits (`Session::edit_if`), so a failure puts back what was there, and the whole is one undo step.
//!
//! **How a place is written.**
//!
//! * *Text*: one pass over the shape's parts ([`rewrite_parts`]). The characters outside the matches stay in their runs; the text that replaces a match joins the run of
//!   the match's first character, as `shape.set_text`'s range does; a match across runs takes the characters of the later runs out of them; the
//!   markers and the fields stay where they are. A match that touches what a field shows is left. **A shape that shows its master's text** is given a `Text` of its own, made
//!   of the master's parts with the change in them, as `shape.set_text`'s range does; the master and the other shapes that show its text are not written.
//! * *Name*: the shape's `Name` (and its `NameU` when it was the same). The new name must be one a name may be ([`diacraft_doc::check_text`]).
//! * *Shape data and user-defined cells*: the cell's `Value`. A quoted-string formula stays a quoted-string formula with the new text, a constant stays a constant (and
//!   must still read as text, not as a number), and a cell a formula works out is left. A cell with `GUARD` on it is left.
//!
//! After the writes, what reads a changed text or cell is recalculated once for the page ([`settle_cells_on_pages`]).
//!
//! **A shape on a locked layer is passed over**: a replace across a page, the drawing or a selection that holds a group names no shape it
//! edits, so the registry's rule does not see the shapes it reaches. Each shape is judged by its own `LayerMember`, a member of a group by its own; every match
//! of one on a locked layer is left with [`Why::Locked`] and counted in [`Replaced::locked`], and Find, which only reads, still finds it.

use std::sync::Arc;

use diacraft_doc::{
    CellAddr, CellEdit, CellWrite, Document, Ext, OdfText, Owner, RawNode, ShapeRef, SheetRef, TextPart, Value, WriteOrigin, WriteOutcome,
};

use super::pattern::{Pattern, Refused, Work};
use super::source::{CellHow, How, Kind, Source, Why, Within, master_text_of, quoted, sources, stays_text};
use super::walk::{Flow, Scope, Visit, walk};
use super::{Cursor, MAX_FIND_STEPS, MAX_REPLACEMENTS, Spot, check_scope, too_big};
use crate::draw::settle::settle_cells_on_pages;
use crate::draw::text_edit::{kept_over, shows_something};
use crate::draw::worked::Worked;
use crate::draw::{MAX_TEXT_CHARS, Problem, shape_mut};

/// The most skipped matches a result lists: the count is exact.
pub const MAX_SKIPPED_LISTED: usize = 100;

/// **The most bytes of text one replacement may write, summed over the drawing**: 64 MiB, the size of the engine's other caps on what one command keeps (`snap::reads::MAX_KEPT_BYTES`).
/// Every text a replacement makes is held to a text's longest (`MAX_TEXT_CHARS`) on its own, which is not a cap on the drawing: a Replace All across 76,000 shapes by a long text is 76,000
/// times that. The process's memory budget (`memory.rs`) is judged by `Session::edit_if` **after** the edit has made its copy, so it cannot refuse what the plan has not counted: the plan charges
/// the bytes of every text, name and cell it will make **before it makes it**, and refuses in words past this. What is counted is an upper bound: the whole text the match is in, and the
/// replacement once for each match. Every rewritten text is charged the parts its planned copy retains (`charge_copy`).
pub const MAX_REWRITE_BYTES: u64 = 64 * 1024 * 1024;

/// What a planned place and each of its matches cost in the plan itself, beside the text: charged with it.
const PLACE_BYTES: u64 = 192;
const MATCH_BYTES: u64 = 16;

/// A match that was left, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skipped {
    pub spot: Spot,
    pub start: usize,
    pub end: usize,
    pub why: Why,
}

/// What a replacement did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Replaced {
    /// How many matches were replaced.
    pub replaced: usize,
    /// In how many shapes.
    pub shapes: usize,
    /// The `ID`s of the pages that changed, in order.
    pub pages: Vec<u32>,
    /// The matches that were left, the first [`MAX_SKIPPED_LISTED`] of them.
    pub skipped: Vec<Skipped>,
    /// How many matches were left in all.
    pub skipped_total: usize,
    /// How many of them were left because their shape is on a locked layer ([`Why::Locked`]): counted in `skipped_total` too.
    pub locked: usize,
    /// For one match replaced: where to go on from, after the new text.
    pub next: Option<Cursor>,
    /// The steps the plan took.
    pub steps: u64,
    /// How many sections of shape data or user-defined cells were not read because a shape had too many rows in one (as `Outcome::unread`).
    pub unread: u64,
}

/// What is to be written to one place.
struct PlacePlan {
    kind: Kind,
    row: Option<String>,
    how: How,
    /// The matches to replace, in order.
    apply: Vec<(usize, usize)>,
    /// The place's new text, for a name or a cell.
    new_text: Option<String>,
    /// What a text becomes, for a text.
    block: Option<Block>,
}

/// What a shape's text becomes.
struct Block {
    /// The parts, with the matches replaced.
    parts: Vec<TextPart>,
    /// The ODF data of the shape's own text, which goes with it, as `set_text_range`'s does: the writer matches the file's paragraphs to the new ones by content. A text taken from the master
    /// starts with none.
    ext: Ext<OdfText>,
    /// With no parts left, whether the shape has a master's text that an empty text of its own overrides.
    over_master: bool,
}

/// What is to be written to one shape.
struct ShapePlan {
    page: u32,
    path: Vec<u32>,
    id: u32,
    places: Vec<PlacePlan>,
}

/// A walk of a string that goes forward and turns characters into bytes: each call starts where the one before ended.
struct Walker<'a> {
    text: &'a str,
    chars: usize,
    byte: usize,
}

/// The matches a place's plan leaves: `(start, end, why)`.
type Left = Vec<(usize, usize, Why)>;

/// What a place's plan is: the matches to replace, those left with why, and the new text of a name or a cell.
type Planned = (Vec<(usize, usize)>, Left, Option<String>);

impl<'a> Walker<'a> {
    fn new(text: &'a str) -> Walker<'a> {
        Walker { text, chars: 0, byte: 0 }
    }

    /// The byte of the character `target`, which is not before the last one asked for.
    fn to(&mut self, target: usize) -> usize {
        if target > self.chars {
            let rest = self.text.get(self.byte..).unwrap_or("");
            let skip = target - self.chars;
            let (bytes, chars) = match rest.char_indices().nth(skip) {
                Some((b, _)) => (b, skip),
                None => (rest.len(), rest.chars().count()),
            };
            self.byte = self.byte.saturating_add(bytes);
            self.chars = self.chars.saturating_add(chars);
        }
        self.byte
    }

    /// The characters from `from` to `to`.
    fn slice(&mut self, from: usize, to: usize) -> &'a str {
        let a = self.to(from);
        let b = self.to(to).max(a);
        self.text.get(a..b).unwrap_or("")
    }

    /// The characters from `from` to the end.
    fn rest(&mut self, from: usize) -> &'a str {
        let a = self.to(from);
        self.text.get(a..).unwrap_or("")
    }
}

/// Takes `bytes` off the budget of the text one replacement may write: `Err` in words when that passes [`MAX_REWRITE_BYTES`].
fn charge_bytes(remaining: &mut u64, bytes: u64) -> Result<(), Problem> {
    *remaining = remaining.checked_sub(bytes).ok_or_else(|| {
        Problem::failed(format!(
            "this replacement would write more than {} MiB of text (the budget of one replacement): replace in the selection or on one page, or by shorter text",
            MAX_REWRITE_BYTES >> 20
        ))
    })?;
    Ok(())
}

/// The bytes a place's replacement may write: its text, the replacement once for each match, and the plan's own.
fn bound_of(src: &Source<'_>, matches: usize, with: &str) -> u64 {
    let bytes = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    bytes(src.text.len())
        .saturating_add(bytes(matches).saturating_mul(bytes(with.len())))
        .saturating_add(PLACE_BYTES)
        .saturating_add(bytes(matches).saturating_mul(MATCH_BYTES))
}

#[cfg(any(test, kani))]
thread_local! {
    static MARKUP_VISITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Admit a whole sibling slice before letting its caller visit the first item.
fn charged_items<'a, T>(remaining: &mut u64, items: &'a [T]) -> Result<std::slice::Iter<'a, T>, Problem> {
    charge_bytes(remaining, std::mem::size_of_val(items) as u64)?;
    Ok(items.iter())
}

/// Charge the planned copy of a text's parts and retained markup. The strings are shared. Charge each sibling list by length before visiting it,
/// keeping one iterator per open level even for a wide element.
fn charge_copy(remaining: &mut u64, parts: &[TextPart]) -> Result<(), Problem> {
    let parts = charged_items(remaining, parts)?;
    let mut open = Vec::new();
    for part in parts {
        let root = match part {
            TextPart::Raw(node) => node,
            TextPart::OdfRaw(node) | TextPart::NativeRaw(node) => node.as_ref(),
            _ => continue,
        };
        open.push(charged_items(remaining, std::slice::from_ref(root))?);
        while let Some(siblings) = open.last_mut() {
            let Some(node) = siblings.next() else {
                open.pop();
                continue;
            };
            #[cfg(any(test, kani))]
            MARKUP_VISITS.set(MARKUP_VISITS.get() + 1);
            if let RawNode::Element(element) = node
                && !element.children.is_empty()
            {
                open.push(charged_items(remaining, &element.children)?);
            }
        }
    }
    Ok(())
}

/// What the text of the shape in `visit` becomes once `applied` (matches of `src`, its text) are replaced by `with`.
fn rewritten<'a>(
    worked: &Worked<'a>,
    visit: &Visit<'a, '_>,
    src: &Source<'a>,
    applied: &[(usize, usize)],
    with: &str,
    work: &mut Work,
) -> Result<Block, Refused> {
    let parts = rewrite_parts(&src.parts, applied, with);
    if src.inherited {
        return Ok(Block { parts, ext: Ext::default(), over_master: true });
    }
    let ext = visit.shape.text.as_ref().map(|text| text.ext.clone()).unwrap_or_default();
    // Asked of the search's reader, which maps each master once, and only when nothing is left of the text.
    let over_master = parts.is_empty() && master_text_of(worked, visit, work)?.is_some_and(|master| shows_something(&master.parts));
    Ok(Block { parts, ext, over_master })
}

/// The characters of `old` with `spans` (sorted, not overlapping) replaced by `with`, in one pass.
fn rebuilt(old: &str, spans: &[(usize, usize)], with: &str) -> String {
    let mut out = String::with_capacity(old.len());
    let mut at = Walker::new(old);
    let mut done = 0_usize;
    for &(start, end) in spans {
        out.push_str(at.slice(done, start));
        out.push_str(with);
        done = end;
    }
    out.push_str(at.rest(done));
    out
}

/// The parts of a text with `applied` (matches in the characters the text shows, sorted, not overlapping, none touching a field) replaced by `with`: one pass.
pub(crate) fn rewrite_parts(parts: &[TextPart], applied: &[(usize, usize)], with: &str) -> Vec<TextPart> {
    let mut out: Vec<TextPart> = Vec::with_capacity(parts.len());
    let mut pos = 0_usize;
    let mut next = 0_usize;
    for part in parts {
        match part {
            TextPart::Chars(s) => {
                let n = s.chars().count();
                let end_of_part = pos.saturating_add(n);
                // Matches this part holds some of: the first one still open starts before the part's end.
                if !applied.get(next).is_some_and(|&(start, _)| start < end_of_part) {
                    out.push(part.clone());
                    pos = end_of_part;
                    continue;
                }
                let mut text = String::with_capacity(s.len());
                let mut at = Walker::new(s);
                let mut copied = pos;
                while let Some(&(start, end)) = applied.get(next) {
                    if start >= end_of_part {
                        break;
                    }
                    text.push_str(at.slice(copied - pos, start.max(pos) - pos));
                    if start >= pos {
                        text.push_str(with);
                    }
                    copied = end.min(end_of_part);
                    if end <= end_of_part {
                        next += 1;
                    } else {
                        break;
                    }
                }
                text.push_str(at.rest(copied - pos));
                // A part with no characters left is taken out; the markers beside it stay.
                if !text.is_empty() {
                    out.push(TextPart::Chars(Arc::from(text)));
                }
                pos = end_of_part;
            }
            TextPart::Fld { text, .. } => {
                pos = pos.saturating_add(text.chars().count());
                out.push(part.clone());
            }
            other => out.push(other.clone()),
        }
    }
    out
}

/// Whether the match `(start, end)` touches a field's result, for matches and `fields` that are both sorted: `fi` is where the walk of the fields has got to.
pub(crate) fn touches_field(fields: &[(usize, usize)], fi: &mut usize, start: usize, end: usize) -> bool {
    while fields.get(*fi).is_some_and(|&(_, field_end)| field_end <= start) {
        *fi += 1;
    }
    fields.get(*fi).is_some_and(|&(field_start, _)| field_start < end)
}

/// A place's matches, split into those to replace and those left, with the bytes charged against the remaining budget before any of the text is made.
fn plan_place(src: &Source<'_>, matches: Vec<(usize, usize)>, with: &str, remaining: &mut u64) -> Result<Planned, Problem> {
    let with_chars = with.chars().count();
    let old = src.text.chars().count();
    let all_left = |why: Why, matches: Vec<(usize, usize)>| -> Result<Planned, Problem> {
        Ok((Vec::new(), matches.into_iter().map(|(s, e)| (s, e, why)).collect(), None))
    };
    // How long the text is once `matches` are replaced.
    let grown = |matches: &[(usize, usize)]| -> usize {
        let removed: usize = matches.iter().map(|&(s, e)| e.saturating_sub(s)).fold(0, usize::saturating_add);
        old.saturating_sub(removed).saturating_add(matches.len().saturating_mul(with_chars))
    };
    match &src.how {
        How::Text { fields } => {
            let mut fi = 0_usize;
            let mut apply: Vec<(usize, usize)> = Vec::with_capacity(matches.len());
            let mut left: Left = Vec::new();
            for (s, e) in matches {
                if touches_field(fields, &mut fi, s, e) {
                    left.push((s, e, Why::InField));
                } else {
                    apply.push((s, e));
                }
            }
            let new_len = grown(&apply);
            if !apply.is_empty() && new_len > MAX_TEXT_CHARS && new_len > old {
                left.extend(apply.into_iter().map(|(s, e)| (s, e, Why::TooLong)));
                return Ok((Vec::new(), left, None));
            }
            if !apply.is_empty() {
                charge_bytes(remaining, bound_of(src, apply.len(), with))?;
                charge_copy(remaining, &src.parts)?;
            }
            Ok((apply, left, None))
        }
        How::Name => {
            if grown(&matches) > diacraft_doc::MAX_NAME_CHARS {
                return all_left(Why::NotAllowed, matches);
            }
            charge_bytes(remaining, bound_of(src, matches.len(), with))?;
            let new = rebuilt(&src.text, &matches, with);
            if diacraft_doc::check_text(&new).is_err() {
                return all_left(Why::NotAllowed, matches);
            }
            Ok((matches, Vec::new(), Some(new)))
        }
        How::Cell { how: CellHow::Computed, .. } => all_left(Why::Computed, matches),
        How::Cell { how, .. } => {
            let new_len = grown(&matches);
            if new_len > MAX_TEXT_CHARS && new_len > old {
                return all_left(Why::TooLong, matches);
            }
            charge_bytes(remaining, bound_of(src, matches.len(), with))?;
            let new = rebuilt(&src.text, &matches, with);
            let text_ok = crate::draw::text_edit::check_text(&new).is_ok();
            let reads_ok = *how == CellHow::Literal || stays_text(&new);
            if !text_ok || !reads_ok {
                return all_left(Why::NotAllowed, matches);
            }
            Ok((matches, Vec::new(), Some(new)))
        }
    }
}

/// Replaces the matches of `pattern` in `scope` by `with`, or the one match `at` (`(spot, start, end)`).
///
/// With `at`, the match must still be there, and if it is one that is left (a field's, a computed cell's) that is the error. Without it every match is replaced, those
/// that cannot be being listed in [`Replaced::skipped`]. The document is as it was if this is an error. `with` is checked like any text of a shape
/// (no control characters but a tab and a line feed). An empty `with` takes the matches out.
pub fn replace(
    doc: &mut Document,
    scope: &Scope,
    pattern: &Pattern,
    with: &str,
    within: Within,
    at: Option<(&Spot, usize, usize)>,
) -> Result<Replaced, Problem> {
    replace_with_budget(doc, scope, pattern, with, within, at, MAX_REWRITE_BYTES)
}

fn replace_with_budget(
    doc: &mut Document,
    scope: &Scope,
    pattern: &Pattern,
    with: &str,
    within: Within,
    at: Option<(&Spot, usize, usize)>,
    mut remaining: u64,
) -> Result<Replaced, Problem> {
    let mut plans: Vec<ShapePlan> = Vec::new();
    let mut skipped_all: Vec<Skipped> = Vec::new();
    let mut skipped_total = 0_usize;
    let mut planned = 0_usize;
    let mut refusal: Option<Problem> = None;
    // The matches on locked layers are left, and counted: each shape by its own list, a member of a group by its own.
    let mut locks = crate::draw::layers::Locks::default();
    let mut locked = 0_usize;
        walk(shared, scope, &mut work, &mut |visit, work| {
            if let Some((spot, _, _)) = at
            let sheet = || SheetRef::Shape(ShapeRef { owner: Owner::Page(visit.page), path: visit.path.to_vec() });
            let on_locked = match locks.of(&worked, visit.page, visit.shape, sheet) {
                Ok(layer) => layer.is_some(),
                Err(problem) => {
                    refusal = Some(problem);
                    return Ok(Flow::Stop);
                }
            };
            let list = sources(&worked, visit, within, work)?;
            let mut places: Vec<PlacePlan> = Vec::new();
            for src in list {
                if let Some((spot, _, _)) = at
                    && (src.kind != spot.kind || src.row != spot.row)
                {
                    continue;
                }
                pattern.find_in(&src.text, 0, work, |s, e| {
                    refusal = Some(Problem::failed(format!(
                    return Ok(Flow::Stop);
                }
                if let Some((_, start, end)) = at {
                    matches.retain(|&(s, e)| s == start && e == end);
                }
                if matches.is_empty() {
                    continue;
                    plan_place(&src, matches, with, &mut remaining)
                        refusal = Some(problem);
                        return Ok(Flow::Stop);
                    }
                };
                if on_locked {
                    locked = locked.saturating_add(left.len());
                planned = planned.saturating_add(apply.len()).saturating_add(left.len());
                    skipped_total = skipped_total.saturating_add(1);
                    if skipped_all.len() < MAX_SKIPPED_LISTED {
                        skipped_all.push(Skipped { spot: spot.clone(), start, end, why });
                    }
                }
                if !apply.is_empty() {
                    let (how, block) = match &src.how {
                        How::Text { .. } => (How::Text { fields: Vec::new() }, Some(rewritten(&worked, visit, &src, &apply, with, work)?)),
                        other => (other.clone(), None),
                    };
                    places.push(PlacePlan { kind: src.kind, row: src.row.clone(), how, apply, new_text, block });
                }
            }
            if !places.is_empty() {
                plans.push(ShapePlan { page: visit.page, path: visit.path.to_vec(), id: visit.shape.id, places });
            }
            Ok(if at.is_some() { Flow::Stop } else { Flow::Next })
        })
        .map_err(|Refused| too_big())?;
    }
    if let Some(problem) = refusal {
        return Err(problem);
    }
    if let Some((spot, start, end)) = at
        && plans.is_empty()
    {
        return Err(match skipped_all.first() {
    let mut result = Replaced { skipped: skipped_all, skipped_total, locked, steps, unread: work.unread(), ..Replaced::default() };
    if plans.is_empty() {
        return Ok(result);
    }
    // The writes. Names and texts are written to the shapes; cells go through the document's batch of writes, which judges a guard.
    let was = doc.clone();
    for (shape_ix, plan) in plans.iter_mut().enumerate() {
    // The tally. A cell that a guard kept is a match left.
    let mut pages: Vec<u32> = Vec::new();
    let by_page: Vec<(u32, Vec<(SheetRef, CellAddr)>)> = pages
        .iter()
        .map(|page| {
        })
        .collect();
    // The connectors glued to the shapes the recalculation moved are routed again within one budget for all the pages.
    settle_cells_on_pages(doc, &was, by_page)?;
    result.pages = pages;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
}

#[cfg(kani)]
mod kani_proofs;
