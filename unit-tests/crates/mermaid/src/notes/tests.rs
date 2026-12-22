use super::{Notes, class};

#[test]
fn the_classes_come_in_the_order_of_the_table_and_each_is_listed_once() {
    let mut notes = Notes::default();
    notes.count(class::DIRECTIVE_IGNORED, 1);
    notes.count(class::SUBGRAPHS_UNFRAMED, 1);
    assert_eq!(notes.iter().map(|(name, _)| name).collect::<Vec<_>>(), [class::SUBGRAPHS_UNFRAMED, class::DIRECTIVE_IGNORED]);
    let mut all = class::ALL.to_vec();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), class::ALL.len());
}
