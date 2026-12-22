use super::*;
use crate::index::ReadCost;

/// A drawing of `n` pages under the `ID`s `ids` (`n` of them), and the index and baseline of a file that has pages `0` to `n - 1` under those `ID`s.
fn file_of(n: usize) -> (Document, ShapeIndex) {
    let mut base = Document::empty();
    let mut index = ShapeIndex::default();
    for k in 0..n {
        base.pages.push(Arc::new(Page::new(u32::try_from(k).unwrap(), &format!("p{k}"))));
        index.push(PageShapes::new(PageSource::Page(k)).with_page_id(u32::try_from(k).unwrap()));
    }
    (base, ShapeIndex::from_pages((0..n).filter_map(|k| index.page(k).cloned()).collect(), ReadCost::default()))
}

fn model_of(ids: &[u32]) -> Document {
    let mut doc = Document::empty();
    for id in ids {
        doc.pages.push(Arc::new(Page::new(*id, &format!("p{id}"))));
    }
    doc
}

fn plan_of(doc: &Document, base: &Document, index: &ShapeIndex, work: &mut WriteWork) -> Result<Structure, WriteError> {
    of(doc, base, index, index, false, &Limits::default(), work)
}

#[test]
fn pages_of_the_same_ids_in_the_same_order_are_no_change_and_each_other_case_is_found_by_id() {
    let (base, index) = file_of(4);
    let mut work = WriteWork::default();
    let same = plan_of(&model_of(&[0, 1, 2, 3]), &base, &index, &mut work).unwrap();
    assert!(!same.any() && !same.by_id && same.deleted.is_empty());
    assert_eq!(same.order, [Slot::Old(0), Slot::Old(1), Slot::Old(2), Slot::Old(3)]);
    // One taken away, one added, the rest in another order.
    let moved = plan_of(&model_of(&[3, 0, 7, 2]), &base, &index, &mut work).unwrap();
    assert!(moved.any() && moved.by_id && moved.reordered);
    assert_eq!(moved.matched, [Some(3), Some(0), None, Some(2)]);
    assert_eq!(moved.order, [Slot::Old(3), Slot::Old(0), Slot::New(2), Slot::Old(2)]);
    assert_eq!((moved.deleted.as_slice(), moved.deleted_held.as_slice()), ([1].as_slice(), [1].as_slice()));
    assert_eq!(moved.elements, 4);
    // A rename alone is a structure that is not a move.
    let mut renamed = model_of(&[0, 1, 2, 3]);
    Arc::make_mut(renamed.pages.get_mut(2).unwrap()).name = Arc::from("other");
    let renamed = plan_of(&renamed, &base, &index, &mut work).unwrap();
    assert!(renamed.any() && !renamed.reordered && renamed.renamed == [2] && renamed.deleted.is_empty());
    // Nothing taken away and nothing moved: only pages added.
    let added = plan_of(&model_of(&[0, 1, 2, 3, 4]), &base, &index, &mut work).unwrap();
    assert!(added.any() && !added.reordered && added.deleted.is_empty());
    assert_eq!(added.order.last(), Some(&Slot::New(4)));
    assert_eq!(added.base_sheets.len(), 4, "the sheets of the file's pages are kept for the size of a page added");
    assert!(moved.base_sheets.len() == 4 && same.base_sheets.is_empty());
}

#[test]
fn pages_that_cannot_be_told_apart_are_refused_when_they_change_and_not_otherwise() {
    let (base, index) = file_of(3);
    let mut work = WriteWork::default();
    // Two pages of the model of one ID, with a page taken away: refused in words.
    let twice = model_of(&[1, 1]);
    assert!(matches!(plan_of(&twice, &base, &index, &mut work), Err(WriteError::Unsupported(w)) if w.contains("cannot be told apart")));
    // Two entries of the index of one ID, and a model that changes the pages: the same.
    let (twin_base, twin_index) = {
        let mut base = Document::empty();
        let mut index = ShapeIndex::default();
        for k in 0..3 {
            base.pages.push(Arc::new(Page::new(5, &format!("p{k}"))));
            index.push(PageShapes::new(PageSource::Page(k)).with_page_id(5));
        }
        (base, index)
    };
    assert!(
        matches!(plan_of(&model_of(&[5]), &twin_base, &twin_index, &mut work), Err(WriteError::Unsupported(w)) if w.contains("cannot be told apart"))
    );
    // The same IDs in the same order are matched by place, twins or not, and saved as they are.
    let unchanged = plan_of(&twin_base, &twin_base, &twin_index, &mut work).unwrap();
    assert!(!unchanged.any());
    // And an entry of the index that says no ID is no index to match pages by, when the pages changed.
    let mut nameless = ShapeIndex::default();
    nameless.push(PageShapes::new(PageSource::Page(0)));
    let (one_base, _) = file_of(1);
    assert!(matches!(plan_of(&model_of(&[9]), &one_base, &nameless, &mut work), Err(WriteError::Mismatch(_))));
}

#[test]
fn a_drawing_keeps_a_page_and_a_page_that_is_not_a_background_does_not_follow_one() {
    let (base, index) = file_of(2);
    let mut work = WriteWork::default();
    let words = |r: Result<Structure, WriteError>| match r {
        Err(WriteError::Unsupported(w)) => w,
        other => panic!("{other:?}"),
    };
    assert!(words(plan_of(&model_of(&[]), &base, &index, &mut work)).contains("no page"));
    // A foreground page put after a page that is a background: the file reads its pages first.
    let mut doc = model_of(&[0, 5]);
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).background = true;
    let background_first = plan_of(&doc, &base, &index, &mut work);
    assert!(background_first.is_err(), "{background_first:?}");
}

#[test]
fn the_places_the_elements_have_after_the_save_follow_the_order_with_the_pages_added_after_those_the_file_has() {
    let st = Structure { order: vec![Slot::Old(2), Slot::New(1), Slot::Old(0)], deleted: vec![1], elements: 3, ..Structure::default() };
    // Elements 0 and 2 of the file move to places 2 and 0, element 1 is taken away, and the page added (the first after the file's three) is put at place 1.
    assert_eq!(ordinals(&st, 3).unwrap(), [2, usize::MAX, 0, 1]);
    assert!(matches!(ordinals(&st, 4), Err(WriteError::Mismatch(_))), "a part of other pages than the file was read with");
    assert_eq!(ordinals(&Structure::default(), 3).unwrap(), [0, 1, 2], "no change: each element where it is");
}

#[test]
fn the_plan_of_pages_costs_steps_in_proportion_to_their_number_at_the_most_pages_a_drawing_holds() {
    let steps = |n: usize| {
        let (base, index) = file_of(n);
        let ids: Vec<u32> = (0..u32::try_from(n).unwrap()).rev().collect();
        let mut work = WriteWork::default();
        let st = plan_of(&model_of(&ids), &base, &index, &mut work).unwrap();
        assert!(st.reordered && st.deleted.is_empty());
        let old: Vec<usize> = st.order.iter().filter_map(|s| if let Slot::Old(k) = s { Some(*k) } else { None }).collect();
        assert_eq!(old.len(), n);
        // The pages that stay are a longest run that keeps its order: one page of a reversed drawing, and the rest move.
        assert_eq!(super::super::plan::longest_run(&old).len(), 1);
        ordinals(&st, n).unwrap();
        work.page_steps
    };
    let (half, full) = (steps(500), steps(1_000));
    assert_eq!(half, 2 * 500, "each page of the model and of the index once");
    assert_eq!(full, 2 * half, "in proportion to the pages");
    // One page more than the most is refused before any page is looked at.
    let (base, index) = file_of(1);
    let mut work = WriteWork::default();
    let too_many: Vec<u32> = (0..1_001).collect();
    assert!(matches!(plan_of(&model_of(&too_many), &base, &index, &mut work), Err(WriteError::Limit { max: 1_000, .. })));
    assert_eq!(work.page_steps, 0);
}
