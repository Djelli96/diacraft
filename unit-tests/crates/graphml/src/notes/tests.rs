use super::class;

#[test]
fn every_class_is_listed_once_and_is_this_readers() {
    let mut all = class::ALL.to_vec();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), class::ALL.len());
    assert!(all.iter().all(|class| class.starts_with("graphml_")));
}
