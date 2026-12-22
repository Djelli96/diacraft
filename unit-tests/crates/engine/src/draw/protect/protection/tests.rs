use std::collections::HashSet;

use super::*;

#[test]
fn every_lock_has_its_own_word_cell_and_label_and_a_key_finds_it() {
    let words: HashSet<&str> = Lock::ALL.iter().map(|l| l.word()).collect();
    let cells: HashSet<&str> = Lock::ALL.iter().map(|l| l.cell()).collect();
    let labels: HashSet<&str> = Lock::ALL.iter().map(|l| l.label()).collect();
    assert_eq!((words.len(), cells.len(), labels.len()), (25, 25, 25));
    for lock in Lock::ALL {
        assert_eq!(Lock::from_key(lock.word()), Some(lock));
        assert_eq!(Lock::from_key(lock.cell()), Some(lock));
        assert!(diacraft_doc::cell_info(None, lock.cell()).listed, "{} is in the catalogue", lock.cell());
    }
    assert_eq!(Lock::from_key("Width"), None, "a key is exact");
    assert_eq!(Lock::from_key("lockwidth"), None);
}

#[test]
fn the_dialog_has_nineteen_boxes_and_the_six_sheet_only_locks_are_last() {
    assert_eq!(Lock::boxed().len(), 19);
    assert_eq!(Lock::boxed().first(), Some(&Lock::Width));
    assert_eq!(Lock::boxed().last(), Some(&Lock::ThemeIndex));
    let rest: Vec<Lock> = Lock::ALL.iter().skip(Lock::BOXES).copied().collect();
    assert_eq!(rest, [Lock::CalcWH, Lock::Crop, Lock::CustProp, Lock::Group, Lock::Variation, Lock::VtxEdit]);
    // `shape.protect` sorts the locks it is given by the enum's order, which must be `Lock::ALL`'s.
    assert!(Lock::ALL.windows(2).all(|w| w[0] < w[1]));
}
