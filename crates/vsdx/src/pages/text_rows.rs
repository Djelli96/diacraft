//! The rows of letters, paragraphs and tabs that a shape is written with: the ones its words use.
//!
//! A marker in the text of a shape names the row of `Character`, `Paragraph` or `Tabs` that formats what follows it, and a text with no marker takes the first row. In
//! the files of the program that opens ours **each row past the first is named by a marker**, and a shape on a page that shows
//! fewer formats than its master says so with a deleted row. A drawing here can hold a row that no words use: a master states one, or a person types over a
//! text of two formats. Such a row is not written, and one that the words of the master shape name is written as deleted.
//!
//! A row that no words used in the file saved into stays as that file has it, whoever wrote it. So does a row of a master that the words of one of its shapes name. Such a row is deleted on no
//! other shape of the master: the program that opens the file shows no word of a shape that deletes a row which the words of its master do not use.
//!
//! **The work and the marks are bounded.** Each shape of a page can delete every row of its master, so a small file could ask for the product of the two. A drawing gets
//! [`MOST_DELETED`] marks and [`MOST_LOOKS`] looks, and a shape that would pass either is written as it is.

use std::cell::Cell;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{Document, MAX_ROWS_PER_SECTION, Owner, Page, Resolver, Row, Section, SectionKey, Shape, ShapeRef, SheetRef, Text, TextPart};

use crate::pages::filed::Filed;
use crate::pages::follow::each_shape;

/// The sections whose rows the markers of a text name.
const SECTIONS: [&str; 3] = ["Character", "Paragraph", "Tabs"];

/// The most rows that the shapes of a drawing are given as deleted. The sample files hold 418 in all.
const MOST_DELETED: usize = 100_000;

/// The most rows of masters and parts of texts that are looked at for the shapes of the pages.
const MOST_LOOKS: usize = 20_000_000;

/// What the walk of a drawing's shapes has found.
struct Walk<'d> {
    resolver: Resolver<'d>,
    /// The rows of each master shape that its own words name, for the shapes that hold a row past the first: a shape that stands for one and shows fewer is given the others as deleted.
    masters: HashMap<ShapeRef, Rows>,
    /// The rows of each master shape that the words of a shape standing for it name.
    lent: HashMap<ShapeRef, Rows>,
    found: Vec<Unused>,
    /// What is left of [`MOST_LOOKS`].
    looks: Cell<usize>,
    /// What is left of [`MOST_DELETED`].
    marks: Cell<usize>,
}

/// The rows of one shape that no words use.
struct Unused {
    at: ShapeRef,
    /// The ones that go from the shape.
    gone: Rows,
    /// The ones its master shape has, which it is given as deleted.
    deleted: Rows,
}

/// The `IX` of rows past the first, for each of [`SECTIONS`].
type Rows = [BTreeSet<u32>; 3];

impl<'d> Walk<'d> {
    /// Finds the rows that the shapes of the pages and of the masters use of their master shapes. A shape whose words name such a row reads its cells there, also beside a row of its own.
    fn lent(&mut self) {
        let doc = self.resolver.document();
        let lists = doc.pages.iter().map(|page| (Owner::Page(page.id), &page.shapes));
        for (owner, shapes) in lists.chain(doc.masters.iter().map(|master| (Owner::Master(master.id), &master.shapes))) {
            each_shape(shapes, |path, shape| {
                let used = named(shape.text.as_deref());
                if is_empty(&used) || (shape.master.is_none() && shape.master_shape.is_none()) {
                    return;
                }
                let at = ShapeRef { owner, path: path.to_vec() };
                if let Some(step) = self.resolver.master_step(&at).ok().flatten() {
                    for (all, more) in self.lent.entry(step.shape).or_default().iter_mut().zip(used) {
                        all.extend(more);
                    }
                }
            });
        }
    }

    /// The master shapes that hold a row past the first.
    fn masters(&mut self, held: Option<&Document>) {
        for master in self.resolver.document().masters.iter() {
            if !self.resolver.master(master.id).is_some_and(|first| Arc::ptr_eq(first, master)) {
                continue;
            }
            let filed = Filed::of(held.and_then(|doc| doc.master(master.id)).map(|old| &old.shapes));
            each_shape(&master.shapes, |path, shape| {
                let own = rows_of(shape);
                if shape.del || is_empty(&own) {
                    return;
                }
                let at = ShapeRef { owner: Owner::Master(master.id), path: path.to_vec() };
                let (used, lent) = (named(shape.text.as_deref()), self.lent.get(&at));
                let idle = pick(&own, |section, ix| !has(&used, section, ix) && !lent.is_some_and(|lent| has(lent, section, ix)));
                let gone = self.without_the_files(idle, &filed, shape, |old, _| rows_of(old));
                self.masters.insert(at.clone(), pick(&own, |section, ix| has(&used, section, ix)));
                if !is_empty(&gone) {
                    self.found.push(Unused { at, gone, deleted: Rows::default() });
                }
            });
        }
    }

    /// The shapes of the page that hold a row past the first, themselves or by their masters.
    fn page(&mut self, page: &'d Page, old: Option<&Page>) {
        if old.is_some_and(|old| old.shapes == page.shapes) {
            return;
        }
        let filed = Filed::of(old.map(|old| &old.shapes));
        each_shape(&page.shapes, |path, shape| {
            let own = rows_of(shape);
            let linked = shape.master.is_some() || shape.master_shape.is_some();
            if shape.del || (is_empty(&own) && !(linked && !self.masters.is_empty())) {
                return;
            }
            let at = ShapeRef { owner: Owner::Page(page.id), path: path.to_vec() };
            let step = self.resolver.master_step(&at).ok().flatten();
            let of_master = step.as_ref().and_then(|step| self.masters.get(&step.shape));
            if is_empty(&own) && of_master.is_none() {
                return;
            }
            // A shape with no text of its own shows its master's, whose markers name the shape's rows too.
            let shown = shape.text.as_deref().or_else(|| step.as_ref().and_then(|step| self.resolver.shape(&step.shape))?.text.as_deref());
            if !takes(&self.looks, of_master.map_or(0, count).saturating_add(shown.map_or(0, |text| text.parts.len()))) {
                return;
            }
            let used = named(shown);
            let idle = pick(&own, |section, ix| !has(&used, section, ix));
            let of_master = of_master.map(|rows| pick(&shown_here(shape, rows), |section, ix| !has(&used, section, ix))).unwrap_or_default();
            if is_empty(&idle) && is_empty(&of_master) {
                return;
            }
            let gone = self.without_the_files(pick(&idle, |section, ix| !has(&of_master, section, ix)), &filed, shape, |old, _| rows_of(old));
            let deleted = self.without_the_files(of_master, &filed, shape, shown_here);
            if (!is_empty(&gone) || !is_empty(&deleted)) && takes(&self.marks, count(&deleted)) {
                self.found.push(Unused { at, gone, deleted });
            }
        });
    }

    /// The rows of `idle`, which no words of `shape` use, without the ones that stand so in the file: the file holds the shape of that `ID`, standing for the same master
    /// shape, `there` says the row of it, and its words use the row no more than the ones of `shape` do. None when the looks are used up.
    fn without_the_files(&self, idle: Rows, filed: &Filed<'_>, shape: &Shape, there: impl Fn(&Shape, &Rows) -> Rows) -> Rows {
        if is_empty(&idle) {
            return idle;
        }
        let Some(old) = filed.shape(shape.id).filter(|old| (old.master, old.master_shape) == (shape.master, shape.master_shape)) else { return idle };
        // The words of a shape with none of its own are its master's, which it now shows no more.
        if old.text.is_none() && shape.text.is_some() {
            return idle;
        }
        let rows = old.sheet.sections.iter().map(|section| section.rows.len()).fold(0, usize::saturating_add);
        if !takes(&self.looks, rows.saturating_add(old.text.as_deref().map_or(0, |text| text.parts.len()))) {
            return Rows::default();
        }
        let (stood, used) = (there(old, &idle), named(old.text.as_deref()));
        pick(&idle, |section, ix| has(&used, section, ix) || !has(&stood, section, ix))
    }
}

/// The drawing `doc` with the rows that its words use, or `None` when it holds no others (the common case, which copies nothing).
///
/// `held` is the drawing the file reads as, for a save into it. With no `held`, every row that no words use goes.
pub(crate) fn text_rows(doc: &Document, held: Option<&Document>) -> Option<Document> {
    let (looks, marks) = (Cell::new(MOST_LOOKS), Cell::new(MOST_DELETED));
    let mut walk = Walk { resolver: Resolver::new(doc), masters: HashMap::new(), lent: HashMap::new(), found: Vec::new(), looks, marks };
    walk.lent();
    walk.masters(held);
    let pages: HashMap<u32, &Page> = held.into_iter().flat_map(|doc| doc.pages.iter()).map(|page| (page.id, page.as_ref())).collect();
    for page in doc.pages.iter() {
        if walk.resolver.page(page.id).is_some_and(|first| Arc::ptr_eq(first, page)) {
            walk.page(page, pages.get(&page.id).copied());
        }
    }
    if walk.found.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    for unused in &walk.found {
        take_out(&mut out, unused);
    }
    Some(out)
}

/// Takes the rows of `unused` out of its shape, and marks the ones of its master as deleted there.
fn take_out(doc: &mut Document, unused: &Unused) {
    // The walk found the shape in the drawing this is a copy of.
    let Some(mut counted) = doc.counted_mut(&SheetRef::Shape(unused.at.clone())) else { return };
    for ((name, gone), deleted) in SECTIONS.iter().zip(&unused.gone).zip(&unused.deleted) {
        let key = SectionKey::new(name, None);
        if !gone.is_empty()
            && let Ok(section) = counted.section_mut(&key)
        {
            section.retain_rows(|row| row.ix.is_none_or(|ix| !gone.contains(&ix)));
            if section.rows.is_empty() && section.cells.is_empty() {
                counted.remove_sections(|section| section.name.as_str() == *name && section.ix.is_none() && section.rows.is_empty());
            }
        }
        // Refused only where the shape holds as many sections as one may.
        if !deleted.is_empty()
            && let Ok(section) = counted.section_mut(&key)
        {
            mark_deleted(section, deleted);
            section.sort_rows_by_key(|row| row.ix);
        }
    }
}

/// Holds the rows `deleted` of `section` as deleted, as far as a section holds rows. A row that the section has is replaced where it stands, and the others are put after its rows **all at once**:
/// the unknown nodes of the section are moved by one reading of them, where a row made at a time reads them all for each row (many rows and many nodes: their product).
fn mark_deleted(section: &mut Section, deleted: &BTreeSet<u32>) {
    let row = |ix| Arc::new(Row { ix: Some(ix), del: true, ..Row::default() });
    let mut new = deleted.clone();
    for held in section.rows.iter_mut() {
        if let Some(ix) = held.ix.filter(|ix| new.remove(ix)) {
            *held = row(ix);
        }
    }
    let old = section.rows.len();
    section.rows.extend(new.into_iter().take(MAX_ROWS_PER_SECTION.saturating_sub(old)).map(row));
    let made: Vec<usize> = (old..section.rows.len()).collect();
    section.passthrough.children_inserted(section.cells.len(), old, &made, true);
}

/// The rows past the first that the shape itself holds.
fn rows_of(shape: &Shape) -> Rows {
    SECTIONS.map(|name| {
        let held = sections_of(shape, name).filter(|section| !section.del).flat_map(|section| section.rows.iter());
        held.filter(|row| !row.del).filter_map(|row| row.ix).filter(|ix| *ix > 0).collect()
    })
}

/// The rows of `rows`, a master shape's, without the ones that the shape deletes.
fn shown_here(shape: &Shape, rows: &Rows) -> Rows {
    let deleted = SECTIONS.map(|name| {
        let whole = sections_of(shape, name).any(|section| section.del);
        let some: BTreeSet<u32> =
            sections_of(shape, name).flat_map(|section| section.rows.iter()).filter(|row| row.del).filter_map(|row| row.ix).collect();
        (whole, some)
    });
    pick(rows, |section, ix| deleted.get(section).is_some_and(|(whole, some)| !whole && !some.contains(&ix)))
}

fn sections_of<'s>(shape: &'s Shape, name: &'s str) -> impl Iterator<Item = &'s Arc<Section>> {
    shape.sheet.sections.iter().filter(move |section| section.name.as_str() == name && section.ix.is_none())
}

/// The rows past the first that the markers of `text` name.
fn named(text: Option<&Text>) -> Rows {
    let mut rows = Rows::default();
    for part in text.into_iter().flat_map(|text| &text.parts) {
        let [letters, paragraphs, tabs] = &mut rows;
        match part {
            TextPart::Cp(ix) if *ix > 0 => letters.insert(*ix),
            TextPart::Pp(ix) if *ix > 0 => paragraphs.insert(*ix),
            TextPart::Tp(ix) if *ix > 0 => tabs.insert(*ix),
            _ => false,
        };
    }
    rows
}

/// The rows of `rows` that `keep` says, asked with the place of the section in [`SECTIONS`].
fn pick(rows: &Rows, keep: impl Fn(usize, u32) -> bool) -> Rows {
    let mut place = 0..rows.len();
    rows.each_ref().map(|held| {
        let section = place.next().unwrap_or(usize::MAX);
        held.iter().copied().filter(|ix| keep(section, *ix)).collect()
    })
}

fn has(rows: &Rows, section: usize, ix: u32) -> bool {
    rows.get(section).is_some_and(|held| held.contains(&ix))
}

fn is_empty(rows: &Rows) -> bool {
    rows.iter().all(BTreeSet::is_empty)
}

fn count(rows: &Rows) -> usize {
    rows.iter().map(BTreeSet::len).fold(0, usize::saturating_add)
}

/// Takes `wanted` from what is `left`. → whether there was as much; what is left stays when there was not.
fn takes(left: &Cell<usize>, wanted: usize) -> bool {
    let Some(rest) = left.get().checked_sub(wanted) else { return false };
    left.set(rest);
    true
}
