//! The Inventory report's own rules: what a shape's kind is,
//! which shapes count, the row DiaCraft's own connectors count in and the order of the rows. The walk is the nine's (`scan.rs`,
//! [`super::scan::walk_page`]), and the table and the file are theirs (`table.rs`, `export.rs`); only what a row is differs.
//!
//! **Each rule is one function**, so that a change of the reference's own Inventory report changes one place:
//!
//! * [`kind_name`]: a shape's kind is the `Name` of its master, else its `NameU`, as plain text; none for a shape with no master, a master the
//!   drawing does not hold, or a master whose two names are empty.
//! * [`Tally::add`]: a shape counts when it has a master's name, and so does a connector of DiaCraft's own (`is_own_connector`), by the
//!   kind [`CONNECTOR_KIND`]; a shape with no master's name, a part of a master's instance and a guide do not count.
//! * [`name_order`]: the names from A to Z by their lowercase forms, then by their exact text; a digit is a character.
//! * [`with_what_it_counts`]: the words of a run or an export that counted nothing go on to say what Inventory counts when it read shapes.
//!
//! A tally counts by the master's `ID` while the walk reads (no name is copied for each shape) and turns the masters into names once, at the end; masters
//! of one name share a row. It holds at most one entry for each shape read, so the walk's cap bounds it.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Shape, ShapeRef, SheetRef};

use super::defs::{Report, Rows};
use super::scan::plain_whole;
use crate::draw::Reader;

/// The kind of the connectors DiaCraft's Connector tool makes, which no master makes: the name of the connector of the reference, so that they
/// share a row with the instances of every master of this exact name.
pub const CONNECTOR_KIND: &str = "Dynamic connector";

/// The sentence a run or an export that counted nothing goes on with, when the walk read shapes.
const WHAT_IT_COUNTS: &str = "It counts the shapes that come from a master, and connectors.";

/// The kind of a shape whose `Master` is `master`: the `Name` of that master of `doc`, else its `NameU`, as plain text (`plain_whole`), or `None`
/// (no master's name) when there is no `Master`, when the drawing holds no master of that `ID`, or when both names are empty.
pub fn kind_name(doc: &Document, master: Option<u32>) -> Option<String> {
    let found = doc.master(master?)?;
    [found.name.as_deref(), found.name_u.as_deref()].into_iter().flatten().map(plain_whole).find(|name| !name.is_empty())
}

/// Whether the shape `shape`, at `at`, is a connector of DiaCraft's own: one-dimensional, with no `Master` and no `MasterShape`, and holding the
/// route marker `User.DiaCraftRoute`. A line of the Line tool holds no marker, and a connector of a master counts by its master's name.
fn is_own_connector(reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) -> bool {
    if shape.master.is_some() || shape.master_shape.is_some() {
        return false;
    }
    let sheet = SheetRef::Shape(at.clone());
    reader.is_routed(&sheet) && reader.is_one_d(&sheet)
}

/// The order of two masters' names: by their lowercase forms, each character's Unicode lowercase, and when those are the same, by their exact
/// text, character by character. Names are not read as numbers: "16-Point Star" comes before "5-Point Star".
pub fn name_order(a: &str, b: &str) -> Ordering {
    a.chars().flat_map(char::to_lowercase).cmp(b.chars().flat_map(char::to_lowercase)).then_with(|| a.cmp(b))
}

/// `words`, the message of a run or an export of `report` that counted nothing, as that report ends it: Inventory goes on to say what it counts when
/// the walk read at least one shape (`read` above 0), so that a page of drawn shapes does not seem misread; the words of the nine others stand.
pub fn with_what_it_counts(report: &Report, read: usize, words: String) -> String {
    if report.rows == Rows::ByMaster && read > 0 { format!("{words} {WHAT_IT_COUNTS}") } else { words }
}

/// The shapes of a page counted by kind.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    /// How many counted shapes name each master `ID` whose master has a name.
    by_master: HashMap<u32, usize>,
    /// The `ID`s of the masters that were found to have no name, so that a master is judged once.
    nameless: HashSet<u32>,
    /// How many counted shapes are connectors of DiaCraft's own.
    connectors: usize,
    /// How many shapes were counted in all.
    counted: usize,
}

/// One more on the count of `name`.
fn bump(by_name: &mut HashMap<String, usize>, name: String, n: usize) {
    let held = by_name.entry(name).or_insert(0);
    *held = held.saturating_add(n);
}

impl Tally {
    /// Counts `shape`, which the walk read at `at`, when it counts: a shape whose master has a name, or a connector of DiaCraft's own. Any other
    /// shape is left out.
    pub fn add(&mut self, reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) {
        match shape.master {
            Some(id) => self.add_of_master(reader.doc(), id),
            None if is_own_connector(reader, at, shape) => {
                self.connectors = self.connectors.saturating_add(1);
                self.counted = self.counted.saturating_add(1);
            }
            None => {}
        }
    }

    /// Counts a shape of master `id` when that master of `doc` has a name.
    fn add_of_master(&mut self, doc: &Document, id: u32) {
        if !self.by_master.contains_key(&id) {
            if self.nameless.contains(&id) {
                return;
            }
            if kind_name(doc, Some(id)).is_none() {
                self.nameless.insert(id);
                return;
            }
        }
        let n = self.by_master.entry(id).or_insert(0);
        *n = n.saturating_add(1);
        self.counted = self.counted.saturating_add(1);
    }

    /// How many shapes were counted.
    pub fn counted(&self) -> usize {
        self.counted
    }

    /// The rows: each kind's name with how many shapes are of it, in [`name_order`]; masters of one name share a row, and the connectors of
    /// DiaCraft's own share the row of [`CONNECTOR_KIND`]. Every row, all of them: a caller keeps as many as its cap lets it.
    pub fn rows(&self, doc: &Document) -> Vec<(String, usize)> {
        let mut by_name: HashMap<String, usize> = HashMap::new();
        for (&id, &n) in &self.by_master {
            if let Some(name) = kind_name(doc, Some(id)) {
                bump(&mut by_name, name, n);
            }
        }
        if self.connectors > 0 {
            bump(&mut by_name, CONNECTOR_KIND.to_owned(), self.connectors);
        }
        let mut kinds: Vec<(String, usize)> = by_name.into_iter().collect();
        kinds.sort_unstable_by(|a, b| name_order(&a.0, &b.0));
        kinds
    }
}

/// The note of a run that keeps fewer rows than there are kinds.
pub fn kinds_note(kept: usize) -> String {
    format!("More than {kept} kinds of shape are on the page: the report keeps the first {kept}.")
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use diacraft_doc::{Master, Owner};

    use super::*;

    fn order(names: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = names.iter().map(|s| (*s).to_owned()).collect();
        v.sort_by(|a, b| name_order(a, b));
        v
    }

    #[test]
    fn names_go_from_a_to_z_by_their_lowercase_then_by_their_text() {
        assert_eq!(
            order(&["5-Point Star", "rectangle", "Rectangle", "16-Point Star", "24-Point Star"]),
            ["16-Point Star", "24-Point Star", "5-Point Star", "Rectangle", "rectangle"]
        );
        assert_eq!(name_order("Ab", "ab"), Ordering::Less, "an upper-case letter's code is lower");
        assert_eq!(name_order("abc", "ABD"), Ordering::Less, "the lowercase forms decide first");
        assert_eq!(name_order("", "a"), Ordering::Less);
        assert_eq!(name_order("Éclair", "éclair"), Ordering::Less);
        assert_eq!(name_order("x", "x"), Ordering::Equal);
    }

    #[test]
    fn a_kind_is_the_masters_name_else_its_universal_name_and_none_for_no_name() {
        let mut doc: Document = crate::snap::blank_drawing();
        let named = |id: u32, name: Option<&str>, name_u: Option<&str>| Master {
            id,
            name: name.map(Arc::from),
            name_u: name_u.map(Arc::from),
            ..Master::default()
        };
        for m in [
            named(1, Some(" Pump\n"), Some("PumpU")),
            named(2, None, Some("Valve")),
            named(3, Some(" \t"), Some("Tee")),
            named(4, Some("\u{1}"), Some("  ")),
            named(5, None, None),
        ] {
            doc.add_master(m).unwrap();
        }
        assert_eq!(kind_name(&doc, Some(1)).as_deref(), Some("Pump"), "plain text, trimmed");
        assert_eq!(kind_name(&doc, Some(2)).as_deref(), Some("Valve"));
        assert_eq!(kind_name(&doc, Some(3)).as_deref(), Some("Tee"), "a blank Name gives way to NameU");
        assert_eq!(kind_name(&doc, Some(4)), None);
        assert_eq!(kind_name(&doc, Some(5)), None);
        assert_eq!(kind_name(&doc, Some(9)), None, "no master of that ID");
        assert_eq!(kind_name(&doc, None), None);
    }

    /// A drawing whose masters are the first of `names` (`ID` 1, 2, ...), and the tally of one shape of each master `ID` in `masters` (`None`: a shape with no
    /// master), all read at the first place of the first page.
    fn tallied(names: &[&str], masters: &[Option<u32>]) -> (Document, Tally) {
        let mut doc: Document = crate::snap::blank_drawing();
        for (id, name) in (1_u32..).zip(names) {
            doc.add_master(Master { id, name: Some(Arc::from(*name)), ..Master::default() }).unwrap();
        }
        let mut tally = Tally::default();
        let reader = Reader::new(&doc);
        let at = ShapeRef { owner: Owner::Page(1), path: vec![0] };
        for master in masters {
            tally.add(&reader, &at, &Shape { master: *master, ..Shape::new(1) });
        }
        drop(reader);
        (doc, tally)
    }

    #[test]
    fn a_tally_merges_masters_of_one_name_and_leaves_out_the_nameless() {
        let (doc, tally) = tallied(&["Rectangle", "Rectangle", "circle", ""], &[Some(1), Some(2), Some(2), Some(3), Some(4), Some(77), None]);
        assert_eq!(tally.counted(), 4, "a shape with no master's name is not counted");
        assert_eq!(tally.rows(&doc), [("circle".to_owned(), 1), ("Rectangle".to_owned(), 3)]);
        assert!(Tally::default().rows(&doc).is_empty());
    }

    #[test]
    fn a_master_judged_nameless_stays_nameless_and_is_judged_once() {
        let (doc, tally) = tallied(&[" "], &[Some(1), Some(1), Some(1)]);
        assert_eq!(tally.counted(), 0);
        assert!(tally.rows(&doc).is_empty());
        assert_eq!(tally.nameless.len(), 1);
    }

    #[test]
    fn the_words_of_a_run_that_counted_nothing_go_on_for_inventory_only_and_only_after_reading() {
        let (inventory, door_schedule) = (crate::report::REPORTS[0], crate::report::REPORTS[1]);
        assert_eq!(with_what_it_counts(inventory, 0, "A.".to_owned()), "A.");
        assert_eq!(with_what_it_counts(inventory, 1, "A.".to_owned()), "A. It counts the shapes that come from a master, and connectors.");
        assert_eq!(with_what_it_counts(door_schedule, 5, "A.".to_owned()), "A.", "the other reports keep their one sentence");
    }
}
