use diacraft_doc::{Row, Section};

use super::*;

fn section(rows: &[(&str, Option<u32>)]) -> Arc<Section> {
    let mut s = Section::new("User", None);
    for (name, ix) in rows {
        s.rows.push(Arc::new(Row { name: Some(Arc::from(*name)), ix: *ix, ..Row::default() }));
    }
    Arc::new(s)
}

fn names(layers: &[&Arc<Section>]) -> RowNames {
    RowNames::build(layers, &mut |_| true)
}

fn spell(n: &RowNames, name: &str) -> Spelled {
    n.spell(name, &fold(name))
}

#[test]
fn the_exact_spelling_is_right_as_it_stands_and_another_case_is_respelled() {
    let a = section(&[("Tally9", None)]);
    let n = names(&[&a]);
    assert_eq!(spell(&n, "Tally9"), Spelled::Exact);
    assert_eq!(spell(&n, "TALLY9"), Spelled::As(Arc::from("Tally9")));
    assert_eq!(spell(&n, "tally9"), Spelled::As(Arc::from("Tally9")));
    assert_eq!(spell(&n, "Tally8"), Spelled::Nowhere);
}

#[test]
fn the_lower_ix_wins_and_then_the_earlier_place_and_the_exact_spelling_beats_both() {
    // `TALLY9` comes first in the file but has the higher `IX`.
    let a = section(&[("TALLY9", Some(5)), ("Tally9", Some(2))]);
    let n = names(&[&a]);
    assert_eq!(spell(&n, "tally9"), Spelled::As(Arc::from("Tally9")));
    assert_eq!(spell(&n, "TALLY9"), Spelled::Exact);
    // With no `IX` the place decides.
    let b = section(&[("TALLY9", None), ("Tally9", None)]);
    assert_eq!(spell(&names(&[&b]), "tally9"), Spelled::As(Arc::from("TALLY9")));
    // An `IX` is a number among places: the first row has none (place 0) and the second has 0 too: the earlier place wins the tie.
    let c = section(&[("Aa", None), ("AA", Some(0))]);
    assert_eq!(spell(&names(&[&c]), "aa"), Spelled::As(Arc::from("Aa")));
}

#[test]
fn a_nearer_sheet_comes_before_a_lower_ix_on_a_farther_one() {
    let near = section(&[("TALLY9", Some(9))]);
    let far = section(&[("Tally9", Some(0))]);
    let n = names(&[&near, &far]);
    assert_eq!(spell(&n, "tally9"), Spelled::As(Arc::from("TALLY9")));
    // The exact spelling is found on any sheet.
    assert_eq!(spell(&n, "Tally9"), Spelled::Exact);
}

#[test]
fn a_deleted_row_and_a_row_with_no_name_are_no_names() {
    let mut s = Section::new("User", None);
    s.rows.push(Arc::new(Row { name: Some(Arc::from("Gone")), del: true, ..Row::default() }));
    s.rows.push(Arc::new(Row { ix: Some(1), ..Row::default() }));
    let n = names(&[&Arc::new(s)]);
    assert_eq!(spell(&n, "gone"), Spelled::Nowhere);
    assert_eq!(spell(&n, "Gone"), Spelled::Nowhere);
}

#[test]
fn a_refused_charge_ends_the_listing_with_what_it_reached() {
    let a = section(&[("One", None), ("Two", None), ("Three", None)]);
    let mut left = 2;
    let n = RowNames::build(&[&a], &mut |_| {
        left -= 1;
        left >= 0
    });
    assert_eq!(spell(&n, "ONE"), Spelled::As(Arc::from("One")));
    assert_eq!(spell(&n, "THREE"), Spelled::Nowhere);
}

#[test]
fn spell_row_gives_the_exact_spelling_first_even_of_a_deleted_row_and_else_the_best_twin() {
    // The exact spelling wins over a twin that comes first and has the lower `IX`.
    let a = section(&[("tally9", Some(1)), ("TALLY9", Some(5)), ("Tally9", Some(7))]);
    assert_eq!(spell_row(&[&a], "Tally9").as_deref(), Some("Tally9"));
    assert_eq!(spell_row(&[&a], "TALLY9").as_deref(), Some("TALLY9"));
    // A name no row spells exactly is the twin of the lowest `IX`, and with none the first place, as a formula reads it.
    assert_eq!(spell_row(&[&a], "TaLLy9").as_deref(), Some("tally9"));
    let b = section(&[("Cost", None), ("COST", None)]);
    assert_eq!(spell_row(&[&b], "cost").as_deref(), Some("Cost"));
    assert_eq!(spell_row(&[&a], "Tally8"), None);
    // A deleted row that spells the name is still the row of that spelling: the name is not read as its live twin.
    let mut s = Section::new("User", None);
    s.rows.push(Arc::new(Row { name: Some(Arc::from("Gone")), del: true, ..Row::default() }));
    s.rows.push(Arc::new(Row { name: Some(Arc::from("GONE")), ..Row::default() }));
    let s = Arc::new(s);
    assert_eq!(spell_row(&[&s], "Gone").as_deref(), Some("Gone"));
    assert_eq!(spell_row(&[&s], "gone").as_deref(), Some("GONE"));
}

#[test]
fn spell_row_takes_the_exact_spelling_on_a_farther_sheet_before_a_twin_on_a_nearer_one() {
    let near = section(&[("TALLY9", Some(9))]);
    let far = section(&[("Tally9", Some(0))]);
    assert_eq!(spell_row(&[&near, &far], "Tally9").as_deref(), Some("Tally9"));
    assert_eq!(spell_row(&[&near, &far], "tally9").as_deref(), Some("TALLY9"));
    assert_eq!(spell_row(&[], "tally9"), None);
}

#[test]
fn names_beyond_ascii_fold_too() {
    let a = section(&[("Größe", None)]);
    assert_eq!(spell(&names(&[&a]), "GRÖSSE"), Spelled::Nowhere, "a letter that folds to two is not this rule's");
    assert_eq!(spell(&names(&[&a]), "GRÖßE"), Spelled::As(Arc::from("Größe")));
}
