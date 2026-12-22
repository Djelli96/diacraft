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
