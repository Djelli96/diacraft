use super::*;
use crate::limits::Limits;

fn props(names: &[&str]) -> Vec<(String, String)> {
    names.iter().map(|n| ((*n).to_owned(), format!("v-{n}"))).collect()
}

#[test]
fn an_index_finds_the_first_of_a_name_and_nothing_for_a_name_that_is_not_there() {
    let limits = Limits::default();
    let mut reading = Reading::new(&limits);
    let state = RandomState::new();
    let list = props(&["b", "a", "c", "a", "", "b"]);
    let at = index(&mut reading, &list, &state).unwrap();
    let find = |reading: &mut Reading<'_>, name: &str| search(reading, &at, &list, (name, state.hash_one(name))).unwrap();
    assert_eq!(find(&mut reading, "a"), Some(1), "the first of the two");
    assert_eq!(find(&mut reading, "b"), Some(0));
    assert_eq!(find(&mut reading, "c"), Some(2));
    assert_eq!(find(&mut reading, "d"), None);
    assert_eq!(find(&mut reading, ""), Some(4));
    assert_eq!(search(&mut reading, &Index::new(), &[], ("a", state.hash_one("a"))).unwrap(), None);
}

#[test]
fn a_name_longer_than_a_placeholder_can_name_is_not_in_the_index() {
    let limits = Limits::default();
    let mut reading = Reading::new(&limits);
    let state = RandomState::new();
    let long = "x".repeat(MAX_NAME_BYTES + 1);
    let list = props(&["a", &long]);
    let at = index(&mut reading, &list, &state).unwrap();
    assert_eq!(at.len(), 1);
    assert_eq!(search(&mut reading, &at, &list, (&long, state.hash_one(long.as_str()))).unwrap(), None);
}

#[test]
fn the_index_of_a_list_is_charged_by_its_properties_and_the_bytes_of_its_names_and_a_find_is_a_step() {
    let limits = Limits::default();
    let mut reading = Reading::new(&limits);
    let state = RandomState::new();
    let names: Vec<String> = (0..1_000).map(|i| format!("n{i}")).collect();
    let list: Vec<(String, String)> = names.iter().map(|n| (n.clone(), String::new())).collect();
    let at = index(&mut reading, &list, &state).unwrap();
    let bytes: usize = names.iter().map(String::len).sum();
    assert_eq!(reading.report.work.label_steps, (1_000 + bytes) as u64, "a step for each property and one for each byte of the names");
    search(&mut reading, &at, &list, ("n7", state.hash_one("n7"))).unwrap();
    assert_eq!(reading.report.work.label_steps, (1_000 + bytes + 1) as u64);
}

#[test]
fn names_alike_in_all_but_their_last_byte_are_each_found_with_one_hash() {
    let limits = Limits::default();
    let mut reading = Reading::new(&limits);
    let state = RandomState::new();
    let names: Vec<String> = (0..500).map(|i| format!("{}{i:04}", "p".repeat(4_000))).collect();
    let list: Vec<(String, String)> = names.iter().map(|n| (n.clone(), String::new())).collect();
    let at = index(&mut reading, &list, &state).unwrap();
    for (i, n) in names.iter().enumerate() {
        assert_eq!(search(&mut reading, &at, &list, (n, state.hash_one(n.as_str()))).unwrap(), Some(i));
    }
    let absent = format!("{}9999", "p".repeat(4_000));
    assert_eq!(search(&mut reading, &at, &list, (&absent, state.hash_one(absent.as_str()))).unwrap(), None);
}

#[test]
fn a_text_is_cut_where_a_character_ends() {
    assert_eq!(cut("abc", 2), "ab");
    assert_eq!(cut("a\u{e9}b", 2), "a", "the cut falls inside the second character");
    assert_eq!(cut("a\u{e9}b", 3), "a\u{e9}");
    assert_eq!(cut("abc", 10), "abc");
    assert_eq!(cut("\u{e9}", 1), "");
    assert_eq!(px_text(120.0), "120");
    assert_eq!(px_text(0.5), "0.5");
    assert_eq!(px_text(f64::NAN), "0");
}
