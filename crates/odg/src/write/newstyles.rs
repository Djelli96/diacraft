//! New style sheets: a style sheet the model has that the file lacks (the `Theme` style a theme
//! command makes) is written as **an empty common `graphic` style at the end of `office:styles`** of `styles.xml`, and **the whole of its sheet goes in DiaCraft's
//! document file** (a `style` child keyed by the style's name: `ext::docfile`), since what such a sheet holds (`THEMEVAL` formulas, number cells, rows of
//! gradient stops) has no property of ODF. LibreOffice sees an empty style, which shapes may name as their parent; it drops the document file, and a reader that finds
//! none gives the style no cells.
//!
//! * **Which styles.** Only styles **appended** to the file's: the first ones are the baseline's, unchanged (a change of a style sheet of the file is not written, but
//!   for the one case below), and the IDs of the file's are 0, 1, 2, ... in order, since the reader numbers the common styles so and a style added last is read with
//!   the next number. Each new one has the ID its place gives it, three links that name one style (the root or an earlier one: the form of the parent), a name, a
//!   `NameU` and nothing else of its own (no attribute and no node kept).
//! * **The name**: the `NameU` with each space written `_20_` and any other character an `NCName` does not allow at its place written `_`, its code point in
//!   upper-case hexadecimal and `_`; a name another style of the file has is refused (no `_1` is appended: the document file's entry is keyed by the name, and the
//!   shapes' parents name it). When the result is not the `NameU` the document file carries the `NameU`. `style:display-name` is the sheet's `Name`, written when it
//!   differs from the name.
//! * **The names the file holds**: a style sheet of the file is named by **the name its own markup gives it** (`style:name`, kept by
//!   the read as `NativeStyle::name_u`), and not by the `NameU` the model has, which the document file may have restored to another (a style `My Theme` the file holds as
//!   `My_20_Theme`): a parent written by the model's name named no style, and a second style of that name was not seen as a clash.
//! * **The parent**: `style:parent-style-name` names the style the three links name, and is left out for the root.
//! * **A style the file holds whose markup says nothing** (an empty common style, such as the `Theme` style after a LibreOffice save, which keeps the empty style and drops
//!   the document file) may have its cells and sections changed: the document file carries them as an entry for that style, as for a new one. Any other change of a
//!   style sheet the file holds is refused in words. **A style the model no longer has**, the last of the file's and empty in its markup (an undo of a style sheet a save
//!   added), is taken out of `office:styles`, and the document file loses its entry; any other is refused in words that say to redo.
//!
//! **The model writer** (a drawing no file of this format held, `WriteWork::model_path`) gives the same rules a wider form, since every style sheet it is given is new to the
//! package it makes, **the root's too**: the package holds the root the reader makes of the file's defaults, which is no model's (a VSDX file's root holds its own cells), so **the root's
//! sheet is carried like any other** (`root="1"` in the document file). A new style whose three links name different style sheets, one whose name is empty, too long or another style's,
//! is written as an empty common style whose parent is the style its first link names (the root where that is none) and a name of its own, **and the document file carries the truth**: the links
//! (`line-style`, `fill-style`, `text-style`), the `NameU` and the cells.
//!
//! **The numbering**. An OpenDocument file numbers its common styles by their places (the reader gives the style at place *p* the `ID` *p*), and a VSDX file's style
//! sheets are numbered by `ID`s with gaps (0, 1, 2, 6, 7, 30). The style sheets are written **in the model's order**, so that each is at a place of its own, and **the document file carries the
//! `ID` of each whose `ID` is not its place** (the `id` of its `style` entry: [`crate::ext::docfile`]); the reader gives the `ID`s back, and puts every link it made from the markup (a shape's parent,
//! a style's parent) through the same map. **Every link of the model is an `ID`**, and the places are found by a map of the `ID`s made once ([`places_of`]), so that an `ID` of 4,000,000 is a number
//! and never a place to count to; two style sheets of one `ID` are refused in words ([`WORDS_DUP`]), since a link would name neither. A style sheet with no `NameU` is refused in words
//! ([`WORDS_FORM`]): the file says a style by its name, and the document file keys the entry by it. **The splice writer** (a file the drawing was opened from) keeps its rule for a file whose
//! own numbering is its places: a new style sheet's `ID` is its place. A file whose numbering has gaps (one this crate wrote from a VSDX drawing) has no such rule to keep, and a new style
//! sheet takes any `ID` no other has, which the document file carries as it does a gap.
//!
//! Everything else is refused in words, and nothing is written. **What is written is read back** ([`check`]).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::emit::Pfx;
use super::frame::Editor;
use super::scan::{CommonStyleDef, CommonStyles};
use super::{WriteError, WriteWork};
    // A document with no style sheet at all (the reader always makes the root, so a drawing read from a file is never one) has none to add them after.
    if n == 0 {
        return if doc.styles.is_empty() { Ok(Plan::default()) } else { Err(WORDS_CHANGED) };
    }
    // More style sheets than the reader reads are no file: said before anything is made of them.
    let mut plan = Plan::default();
    // The file's own, in order, with the IDs the reader gave them: unchanged, or (the root excepted) changed in the cells and sections of a sheet the file's markup
    // says nothing of.
    for (at, (old, now)) in base.styles.iter().zip(doc.styles.iter()).enumerate() {
        if model_path && at == 0 && now.id == 0 {
        let carried = if model_path { differs_in_cells_or_name(old, now) } else { markup_is_empty(file, at) && differs_in_cells_alone(old, now) };
    // The last of the file's that the model no longer has: an undo of a style sheet a save added. The root is never taken.
    let keep = doc.styles.len().min(n);
    for at in keep..n {
        let Some(name) = file.get(at).and_then(|f| f.name_u.as_deref()).filter(|_| at != 0 && markup_is_empty(file, at)) else {
    // The model writer's names, made once (the first free, by place).
    let model_named = if model_path {
        let mut probes = 0u64;
        let list = model_names(doc, n, &mut names, &mut probes);
    };
    // The places of the `ID`s, made once and charged by the style sheets, for the style sheets to add (a save that adds none needs none); two style sheets of one `ID` are no numbering. The splice
    // writer holds a new style sheet to its place when the file's own numbering is its places: whether it is is a look at the baseline's `ID`s, made once.
        if !model_path {
            *steps = steps.saturating_add(n as u64);
            own_numbering = base.styles.iter().enumerate().all(|(at, s)| u32::try_from(at).ok() == Some(s.id));
        if !model_path && own_numbering && style.id != place {
        let name = match &model_named {
        if super::splice::has_bad_char(shown) || super::splice::has_bad_char(name_u) {
            return Err(super::splice::WORDS_XML_CHAR);
        }
        let link = if model_path { markup_links(doc, at, &places).line.unwrap_or(0) } else { style.sheet.links.line.unwrap_or(0) };
                Some(match &model_named {
                    Some(list) if at_parent >= n => list.get(at_parent - n).cloned().ok_or(WORDS_FORM)?,
                    _ => doc.styles.get(at_parent).and_then(|p| odf_name(p, n, at_parent, file)).ok_or(WORDS_FORM)?,
    Ok(plan)
        let escape = |t: &str| super::splice::escape_value(t, b'"');
    fn is_empty(&self) -> bool {
/// a lost sheet. **A package of more than [`super::MOST_READ_BACK`] bytes is not read again** (the read is counted: [`WriteWork::read_back_bytes`]).
    if expect.is_empty() || bytes.len() > super::MOST_READ_BACK {
pub(crate) fn links_written(diff: &super::compare::Diff) -> Vec<(usize, u32, Links)> {
mod tests {
    use super::*;
        let sheet = diacraft_doc::Sheet {
            links: diacraft_doc::Links { line: Some(link), fill: Some(link), text: Some(link) },
            ..diacraft_doc::Sheet::default()
        };
        let base = base();
        let mut steps = 0;
        assert_eq!(planned(&base, &base, &mut steps), Ok(Vec::new()), "nothing new");
        assert_eq!(steps, 3 + 1, "a step for each style and one more");
        let with = |extra: Vec<std::sync::Arc<Style>>| {
            let mut all: Vec<std::sync::Arc<Style>> = base.styles.iter().cloned().collect();
            all.extend(extra);
            document(all)
        };
        // One new style on the root, one on an earlier style, one on a new one: parents by the names the file holds them by.
        let made = planned(&with(vec![style(3, "Theme", 0), style(4, "My Theme", 3), style(5, "Third", 2)]), &base, &mut 0).unwrap();
        // Changes of the file's own styles, a style taken away and a root that changed are the old refusal.
        // A baseline whose IDs are not its places (a file whose document file restored them) is the file's own, and is no change when the model holds it as it is.
        let mut gap: Vec<std::sync::Arc<Style>> = base.styles.iter().cloned().collect();
        // A style sheet of the file whose ID changed is a change of it.
        // A new style whose form is not the one the file can say.
        // What the style's element kept (attributes, elements) rides in DiaCraft's document file: it is no reason to refuse the style.
        assert!(planned(&with(vec![kept]), &base, &mut 0).is_ok());
        // Two new styles that would be one name.
        assert_eq!(planned(&with(vec![style(3, "A B", 0), style(4, "A_20_B", 0)]), &base, &mut 0), Err(WORDS_FORM));
        // A character XML cannot hold in the display name.
        assert_eq!(planned(&with(vec![std::sync::Arc::new(shown)]), &base, &mut 0), Err(super::super::splice::WORDS_XML_CHAR));
    fn package_with(common: &str, auto: &str, shapes: &str) -> Vec<u8> {
        let new = vec![NewStyle {
            id: u32::try_from(at).unwrap(),
            place: u32::try_from(at).unwrap(),
            name: "Theme".to_owned(),
            display: None,
            parent: None,
        }];
        other.styles = diacraft_doc::SharedVec::from_vec(
            other.styles.iter().take(at).cloned().chain(std::iter::once(std::sync::Arc::new(model_style))).collect(),
        );
    /// unchecked (the review's concern: a themed drawing writes a parent for every shape put on it, so this read is made on most saves of one).
        assert!(check(&vec![0u8; super::super::MOST_READ_BACK + 1], &doc, &expect, &ShapeIndex::default(), &limits, &mut work).is_ok());
        let refused = check(&vec![0u8; super::super::MOST_READ_BACK], &doc, &expect, &ShapeIndex::default(), &limits, &mut work);
        assert!(matches!(&refused, Err(WriteError::SelfCheck(words)) if words.contains("does not read again")), "{refused:?}");
        assert_eq!(work.read_back_bytes, super::super::MOST_READ_BACK as u64, "the most is read, and charged");
        let names =
            names_by_id(&document(all), &base, &[], &[NewStyle { id: 3, place: 3, name: "My_20_Theme".to_owned(), display: None, parent: None }]);
}
