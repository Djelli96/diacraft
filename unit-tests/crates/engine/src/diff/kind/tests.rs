use super::*;

#[test]
fn every_kind_has_one_id_and_the_table_is_in_the_order_of_the_variants() {
    let mut ids = std::collections::HashSet::new();
    for (at, kind) in ALL.iter().enumerate() {
        assert!(ids.insert(kind.id()), "{} twice", kind.id());
        assert_eq!(Kind::of_id(kind.id()), Some(*kind));
        assert!(!kind.words().is_empty());
        if let Some(next) = ALL.get(at + 1) {
            assert!(kind < next, "{kind:?} is before {next:?} in the table");
        }
    }
    assert_eq!(Kind::of_id("no_such_kind"), None);
}

#[test]
fn every_group_is_used_and_named() {
    for group in GROUPS {
        assert!(ALL.iter().any(|k| k.group() == group), "{group:?} holds no kind");
        assert!(!group.words().is_empty() && !group.id().is_empty());
    }
}
