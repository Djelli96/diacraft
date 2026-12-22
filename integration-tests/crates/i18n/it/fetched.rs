//! The catalogs a program is given while it runs (the browser build carries none): the rows show once given, the language stays, and only an offered language is taken.
//!
//! A test installs catalogs for the whole process (nextest runs each test in its own).

use diacraft_i18n::{CATALOG_ASSETS, Catalogs, current, has_rows, install, offered, provide, set_language, text};

/// The catalogs of a build that carries none for German.
fn none_carried() -> &'static Catalogs {
    install(Catalogs::from_owned("de", ""))
}

#[test]
fn every_offered_language_but_english_has_an_asset_name() {
    let codes: Vec<&str> = offered().iter().map(|info| info.code).filter(|code| *code != "en").collect();
    assert_eq!(CATALOG_ASSETS.iter().map(|(code, _)| *code).collect::<Vec<_>>(), codes);
    assert!(CATALOG_ASSETS.iter().all(|(code, key)| *key == format!("catalog-{code}")));
}

#[test]
fn the_catalogs_the_desktop_carries_have_rows() {
    assert!(has_rows("en") && has_rows("de"));
}

#[test]
fn a_given_catalog_is_looked_up_and_the_language_stays() {
    let catalogs = none_carried();
    set_language(catalogs.lang("de").expect("German is listed"));
    assert!(!has_rows("de"));
    assert_eq!(text("Home"), "Home", "English until the rows are here");
    provide("de", "ribbon\tHome\tStartseite-Test\n\tHome\tStartseite-Test\n").unwrap();
    assert!(has_rows("de"));
    assert_eq!(text("Home"), "Startseite-Test", "the language is still German");
    assert_eq!(diacraft_i18n::catalogs().info(current()).code, "de");
}

#[test]
fn a_catalog_is_taken_once() {
    let catalogs = none_carried();
    set_language(catalogs.lang("de").expect("German is listed"));
    provide("de", "\tHome\tEins\n").unwrap();
    provide("de", "\tHome\tZwei\n").unwrap();
    assert_eq!(text("Home"), "Eins");
}

#[test]
fn a_language_that_is_not_offered_and_a_text_too_long_are_refused_in_words() {
    none_carried();
    assert!(provide("xx", "\tHome\tX\n").unwrap_err().contains("not a language this program is offered in"));
    let long = "x".repeat(diacraft_i18n::limits::MAX_CATALOG_BYTES + 1);
    assert!(provide("de", &long).unwrap_err().contains("past the"));
    assert!(!has_rows("de"));
}
