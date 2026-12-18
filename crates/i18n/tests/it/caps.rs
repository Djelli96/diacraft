//! A catalog is held to the numbers of the crate before it is used.

use diacraft_i18n::cap_catalog;
use diacraft_i18n::limits::{MAX_CATALOG_BYTES, MAX_ROW_BYTES, MAX_ROWS};

#[test]
fn a_catalog_within_the_numbers_is_kept_as_it_is() {
    let text = "# a comment\n\nribbon\tFile\tDatei\nribbon\tHome\tStart\n";
    let (kept, problems) = cap_catalog(text);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(kept.lines().filter(|line| line.starts_with("ribbon")).count(), 2);
}

#[test]
fn a_catalog_past_the_byte_limit_is_not_used() {
    let text = format!("# {}\n", "x".repeat(MAX_CATALOG_BYTES));
    let (kept, problems) = cap_catalog(&text);
    assert!(kept.is_empty());
    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains(&MAX_CATALOG_BYTES.to_string()), "{problems:?}");
}

#[test]
fn a_catalog_at_the_byte_limit_is_used() {
    let row = "ribbon\tFile\tDatei\n";
    let text = format!("# {}\n{row}", "x".repeat(MAX_CATALOG_BYTES - row.len() - 3));
    assert_eq!(text.len(), MAX_CATALOG_BYTES);
    let (kept, problems) = cap_catalog(&text);
    assert!(problems.is_empty(), "{problems:?}");
    assert!(kept.contains("Datei"));
}

#[test]
fn a_row_past_the_row_limit_is_left_out_and_its_neighbours_stay() {
    let long = format!("ribbon\tFile\t{}", "x".repeat(MAX_ROW_BYTES));
    let text = format!("ribbon\tHome\tStart\n{long}\nribbon\tView\tAnsicht\n");
    let (kept, problems) = cap_catalog(&text);
    assert!(kept.contains("Start") && kept.contains("Ansicht") && !kept.contains("xxxx"));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].starts_with("line 2:"), "{problems:?}");
}

#[test]
fn the_rows_after_the_row_limit_are_left_out_and_comments_are_no_rows() {
    let mut text = String::from("# header\n\n");
    for n in 0..MAX_ROWS + 5 {
        text.push_str(&format!("ribbon\tText {n}\tTeil {n}\n"));
    }
    let (kept, problems) = cap_catalog(&text);
    assert_eq!(kept.lines().filter(|line| line.starts_with("ribbon")).count(), MAX_ROWS);
    assert!(kept.starts_with("# header\n"));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains('5'), "{problems:?}");
}

#[test]
fn many_rows_past_the_row_limit_name_a_few_and_count_the_rest() {
    let long = format!("ribbon\tFile\t{}\n", "x".repeat(MAX_ROW_BYTES));
    let (_, problems) = cap_catalog(&long.repeat(25));
    assert_eq!(problems.len(), 11, "ten named and one count: {problems:?}");
    assert!(problems[10].contains("15 more"), "{problems:?}");
}
