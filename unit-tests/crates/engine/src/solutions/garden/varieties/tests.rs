use super::*;

#[test]
fn none_of_the_twelve_tints_is_the_files_default_and_all_differ() {
    assert!(!TINTS.contains(&DEFAULT_TINT));
    assert_eq!(TINTS.iter().collect::<HashSet<_>>().len(), TINTS.len());
}
