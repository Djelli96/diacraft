use std::collections::BTreeSet;

use super::*;

#[test]
fn every_offered_currency_has_a_name_of_its_own_row() {
    let offered: BTreeSet<&str> = offered_currency_codes().into_iter().collect();
    let named: BTreeSet<&str> = NAMES.iter().map(|(code, _)| *code).collect();
    assert_eq!(named, offered);
    assert_eq!(NAMES.iter().map(|(_, name)| *name).collect::<BTreeSet<_>>().len(), 186, "four names belong to two codes each");
}

#[test]
fn the_list_is_sorted_by_name_without_regard_to_case() {
    let list = currencies();
    assert_eq!(list.len(), 190);
    assert!(list.windows(2).all(|pair| pair[0].1.to_lowercase() <= pair[1].1.to_lowercase()));
    assert_eq!(list.first(), Some(&("AFA", "Afghani")));
    // Letter case aside: `East Caribbean Dollar` stands before `ECU (pre-1998)`, which capitals first would put the other way.
    let at = |code: &str| list.iter().position(|(c, _)| *c == code).unwrap();
    assert!(at("XCD") < at("XEU"));
}

#[test]
fn of_two_currencies_of_one_name_the_one_in_use_comes_first() {
    let list = currencies();
    let at = |code: &str| list.iter().position(|(c, _)| *c == code).unwrap();
    for (now, replaced) in [("PLN", "PLZ"), ("RUB", "RUR"), ("YUM", "YUN"), ("RSD", "CSD")] {
        assert_eq!(at(now) + 1, at(replaced), "{now} then {replaced}");
    }
}
