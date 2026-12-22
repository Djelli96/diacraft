use super::*;

fn sorted(names: &[(Option<&str>, u32)]) -> Vec<String> {
    let mut list: Vec<(Option<&str>, u32)> = names.to_vec();
    list.shared_sort_by(|a, b| by_name((a.0, "sheet.", a.1), (b.0, "sheet.", b.1)));
    list.into_iter().map(|(name, id)| name.map_or_else(|| format!("Sheet.{id}"), str::to_owned)).collect()
}

/// The names: sorted as text, so `Sheet.11` stands before `Sheet.2` and `Sheet.10` before `Sheet.9`.
#[test]
fn names_are_sorted_as_text_with_letter_case_left_out() {
    let names = [(None, 9), (None, 10), (Some("Rectangle"), 12), (None, 1), (None, 11), (None, 2)];
    assert_eq!(sorted(&names), ["Rectangle", "Sheet.1", "Sheet.10", "Sheet.11", "Sheet.2", "Sheet.9"]);
    assert_eq!(sorted(&[(Some("beta"), 1), (Some("Alpha"), 2), (Some("ALPHA"), 1)]), ["ALPHA", "Alpha", "beta"], "one name, then by ID");
}

#[test]
fn the_digits_of_a_row_with_no_name_are_its_id() {
    for id in [0, 1, 9, 10, 4_294_967_295] {
        let word: String = digits_of(id).into_iter().filter(|d| *d != '\0').collect();
        assert_eq!(word, id.to_string());
    }
}
