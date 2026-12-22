//! Unit tests of the work on a list of masters: the order a move gives, the page sheet, and the places.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Master, RawAttrs, Sheet, Value};

use super::*;

fn named(id: u32, name: &str, base: &str) -> Master {
    Master { id, name: Some(Arc::from(name)), raw: RawAttrs::from_pairs([("BaseID".to_owned(), base.to_owned())]), ..Master::default() }
}

fn names(doc: &Document) -> Vec<String> {
    doc.masters.iter().map(|m| m.name.as_deref().unwrap_or("").to_owned()).collect()
}

fn with(names: &[&str]) -> Document {
    let mut doc = Document::new_blank();
    for (k, name) in names.iter().enumerate() {
        let id = u32::try_from(k).unwrap() + 1;
        doc.add_master(named(id, name, &format!("{{base-{k}}}"))).unwrap();
    }
    doc
}

/// Every order a move gives is a rearrangement of the places, the moved ones in their own order and together, and a place past the others puts them last. Catches a move that drops, repeats
/// or reorders a master, and one that splits the moved block.
#[test]
fn a_move_is_a_rearrangement_that_keeps_the_moved_masters_together_in_their_order() {
    for len in 0..=5_usize {
        for mask in 0..(1_usize << len) {
            let picked: Vec<usize> = (0..len).filter(|k| mask & (1 << k) != 0).collect();
            for to in 0..=len + 1 {
                let order = order_after_move(len, &picked, to);
                let mut sorted = order.clone();
                sorted.sort_unstable();
                assert_eq!(sorted, (0..len).collect::<Vec<_>>(), "len {len}, picked {picked:?}, to {to}");
                let at = to.min(len - picked.len());
                assert_eq!(order.get(at..at + picked.len()), Some(&picked[..]), "the moved block stands at {at}: {order:?}");
            }
        }
    }
    // A pick named twice or out of order, and a place that is not there, change nothing they should not.
    assert_eq!(order_after_move(4, &[2, 1, 2, 9], 0), [1, 2, 0, 3]);
    assert_eq!(order_after_move(0, &[0], 3), Vec::<usize>::new());
}

/// A move that changes nothing says so, and one that does puts the masters where the order says. Catches a move that always reports a change, and one that loses a master.
#[test]
fn moving_masters_in_a_document_reports_whether_the_order_changed() {
    let mut doc = with(&["A", "B", "C"]);
    assert!(!move_masters(&mut doc, &[0], 0));
    assert!(move_masters(&mut doc, &[0], 9));
    assert_eq!(names(&doc), ["B", "C", "A"]);
    assert!(move_masters(&mut doc, &[2, 0], 1));
    assert_eq!(names(&doc), ["C", "B", "A"]);
}

/// `put_at` puts the last master at a place and clamps one past the end. Catches an off-by-one and a master that goes missing.
#[test]
fn the_master_added_last_is_put_at_a_place_or_left_last() {
    let mut doc = with(&["A", "B", "C"]);
    put_at(&mut doc, 3, 0);
    assert_eq!(names(&doc), ["C", "A", "B"]);
    put_at(&mut doc, 3, 99);
    assert_eq!(names(&doc), ["A", "B", "C"], "a place past the end is the end");
    put_at(&mut doc, 3, 99);
    assert_eq!(names(&doc), ["A", "B", "C"], "a master already last stays last");
    put_at(&mut doc, 99, 0);
    assert_eq!(names(&doc), ["A", "B", "C"], "no such master, no change");
}

fn number(sheet: &Sheet, name: &str) -> Option<f64> {
    sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}

/// A master's page sheet holds the size and the scale of the page and nothing else, and the size is the one asked for. Catches a page sheet that keeps the print setup of the page, and a size
/// that is not written.
#[test]
fn a_page_sheet_holds_the_size_and_scale_cells_and_the_size_asked_for() {
    let mut page = Sheet::default();
    for (name, value) in [("PageWidth", 11.0), ("PageHeight", 8.5), ("PageScale", 1.0), ("DrawingScale", 2.0), ("PrintMarginTop", 0.25)] {
        page.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_number(value).unwrap())).unwrap();
    }
    let kept = page_sheet(Some(&page), None).unwrap();
    assert_eq!((number(&kept, "PageWidth"), number(&kept, "DrawingScale")), (Some(11.0), Some(2.0)));
    assert!(kept.cell("PrintMarginTop").is_none(), "a page's print setup is not a master's");
    let sized = page_sheet(Some(&page), Some((3.0, 1.5))).unwrap();
    assert_eq!((number(&sized, "PageWidth"), number(&sized, "PageHeight"), number(&sized, "PageScale")), (Some(3.0), Some(1.5), Some(1.0)));
    assert!(page_sheet(Some(&page), Some((f64::NAN, 1.0))).is_err(), "a size that is no number is refused");
    assert!(page_sheet(None, None).unwrap().cells.iter().next().is_none());
}

/// Two seeds give two `BaseID`s and two `UniqueID`s, and a `BaseID` another master holds is not given. Catches masters that share an identity.
#[test]
fn a_new_master_has_identities_no_other_master_holds() {
    let doc = with(&["A"]);
    let (one, raw_one) = identities(&doc, "one");
    let (two, raw_two) = identities(&doc, "two");
    assert_ne!(one, two);
    assert_ne!(raw_one.get("BaseID"), raw_two.get("BaseID"));
    assert!(raw_one.get("BaseID").is_some());
    let mut taken = Document::new_blank();
    taken.add_master(named(1, "A", raw_one.get("BaseID").unwrap())).unwrap();
    let (_, again) = identities(&taken, "one");
    assert_ne!(again.get("BaseID"), raw_one.get("BaseID"), "the BaseID another master holds is not given again");
}
