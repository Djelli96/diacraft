use std::collections::HashSet;

use super::*;

#[test]
fn a_comparison_of_names_is_counted_and_a_lookup_in_a_set_costs_about_one() {
    let before = compared();
    assert!(Counted("a") == Counted("a") && Counted("a") != Counted("b"));
    assert_eq!(compared() - before, 2);
    let set: HashSet<Counted<String>> = (0..1_000).map(|k| Counted(format!("n{k}"))).collect();
    let before = compared();
    for k in 0..1_000 {
        assert!(set.contains(&Counted(format!("n{k}"))));
    }
    let looked = compared() - before;
    assert!((1_000..=1_100).contains(&looked), "{looked} comparisons for 1,000 lookups of names the set holds");
    // A walk through the keys, which is what a linear search is, passes each one.
    let before = compared();
    for k in 0..100 {
        let wanted = Counted(format!("n{k}"));
        assert!(set.iter().any(|name| *name == wanted));
    }
    assert!(compared() - before >= 100, "the walk is counted as it passes the keys");
}
