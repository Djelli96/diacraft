use super::{Cells, MAX_FOLLOW_WRITES};

/// A security-scan finding: the dates' texts were written outside what one edit may write. Every write takes from the one count, and none is made past it.
#[test]
fn every_write_of_an_edit_takes_from_one_count_of_16384() {
    let mut cells = Cells::new();
    assert!(cells.spend(MAX_FOLLOW_WRITES - 1) && cells.spend(1));
    assert!(!cells.cut);
    assert!(!cells.spend(1), "nothing is left");
    assert!(cells.cut, "and the edit says it stopped");
}
