//! Every offered language's catalog against the list of the window's translated words: a row for each row of `i18n/app/source.tsv`, under the row's context, written in
//! the form the English text has, and no row the list has not. A label added to the window shows here as missing until each language has its row;
//! `cargo xtask i18n report` lists what each catalog lacks.

use std::collections::HashSet;

use craft_i18n::catalog::{parse, unescape};
use diacraft_i18n::{Catalogs, ENGLISH_CODE};

/// The list of the words to translate, as `cargo xtask i18n extract` writes it.
const LIST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/app/source.tsv"));

/// The context of the ribbon, the mini toolbar and the Language page of Options.
const RIBBON: &str = "ribbon";

/// The languages with a catalog: every offered language but English, whose texts are the keys.
fn translated() -> Vec<&'static str> {
    Catalogs::embedded().offered().iter().map(|info| info.code).filter(|code| *code != ENGLISH_CODE).collect()
}

/// The catalog of `code` as the tree holds it.
fn catalog_file(code: &str) -> String {
    let path = format!("{}/../../i18n/app/locales/{code}/diacraft.tsv", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The rows of the list: the context of each, empty for a text that has none, and its English text.
fn listed() -> Vec<(String, String)> {
    let lines = LIST.lines().filter(|line| !line.is_empty() && !line.starts_with('#'));
    let rows: Vec<(String, String)> = lines
        .filter_map(|line| {
            let mut columns = line.split('\t');
            let context = columns.next().map(unescape)?.expect("a context the list wrote");
            let english = columns.next().map(unescape)?.expect("an English text the list wrote");
            Some((context, english))
        })
        .collect();
    assert!(rows.len() >= 700, "the list holds the ribbon's words: {}", rows.len());
    rows
}

/// Every offered language has a row for every row of the list, under the row's own context: a word with two meanings has a row for each.
#[test]
fn every_offered_language_has_a_row_for_every_row_of_the_list() {
    let catalogs = Catalogs::embedded();
    let rows = listed();
    let codes = translated();
    assert_eq!(codes, ["da", "de", "es", "fr", "it", "pt-br", "sv"]);
    let mut lacking = Vec::new();
    for code in codes {
        let language = catalogs.lang(code).unwrap_or_else(|| panic!("{code} is offered"));
        let missing = rows.iter().filter(|(context, english)| catalogs.get(language, context, english).is_none());
        lacking.extend(missing.map(|(context, english)| format!("{code}: [{context}] {english}")));
    }
    assert!(
        lacking.is_empty(),
        "{} rows of i18n/app/source.tsv have no translation (`cargo xtask i18n report` lists them by language):\n{}",
        lacking.len(),
        lacking.join("\n")
    );
}

/// No catalog holds a row the list has not, and the reader takes every row: an English text that changed leaves no row behind under its old words.
#[test]
fn no_catalog_holds_a_row_the_list_has_not() {
    let rows: HashSet<(String, String)> = listed().into_iter().collect();
    for code in translated() {
        let (held, problems) = parse(&catalog_file(code), craft_i18n::plural_forms(code));
        assert!(problems.is_empty(), "{code}: {problems:?}");
        let stale: Vec<String> = held
            .iter()
            .filter(|row| !rows.contains(&(row.context.clone(), row.source.clone())))
            .map(|row| format!("[{}] {}", row.context, row.source))
            .collect();
        assert!(stale.is_empty(), "{code}: rows the list has not: {stale:?}");
    }
}

/// A command that opens a window ends in three dots in every language, a sentence ends in a period where the English one does, and no row has blanks at its ends or two
/// blanks together.
#[test]
fn a_translated_row_keeps_the_form_of_the_english_text() {
    let catalogs = Catalogs::embedded();
    for code in translated() {
        let language = catalogs.lang(code).unwrap_or_else(|| panic!("{code} is offered"));
        for (context, english) in listed() {
            let Some(row) = catalogs.get(language, &context, &english) else { continue };
            assert_eq!(row.ends_with("..."), english.ends_with("..."), "{code}: the three dots of `{english}`: `{row}`");
            assert_eq!(row.ends_with('.'), english.ends_with('.'), "{code}: the period of `{english}`: `{row}`");
            assert!(row == row.trim() && !row.contains("  "), "{code}: the blanks of `{english}`: `{row}`");
        }
    }
}

/// A length is written as the boxes of the window read it, in every language: a row for one repeats the English text.
#[test]
fn a_length_is_written_as_the_window_reads_it() {
    let catalogs = Catalogs::embedded();
    let is_length = |text: &str| text.starts_with(|c: char| c.is_ascii_digit()) && [" in", " mm", " pt"].iter().any(|unit| text.ends_with(unit));
    let lengths: Vec<String> =
        listed().into_iter().filter(|(context, english)| context.as_str() == RIBBON && is_length(english)).map(|(_, english)| english).collect();
    assert!(
        lengths.iter().any(|l| l == "0.25 in") && lengths.iter().any(|l| l == "2.5 mm") && lengths.iter().any(|l| l == "1 1/2 pt"),
        "{lengths:?}"
    );
    for code in translated() {
        let language = catalogs.lang(code).unwrap_or_else(|| panic!("{code} is offered"));
        for english in &lengths {
            assert_eq!(catalogs.tc(language, RIBBON, english), english, "{code}");
        }
    }
}

/// A text with no context has a plain row: it answers a lookup that names no context, and one whose context has no row of its own.
#[test]
fn a_text_with_no_context_has_a_plain_row() {
    let catalogs = Catalogs::embedded();
    let portuguese = catalogs.lang("pt-br").unwrap();
    assert_eq!(catalogs.t(portuguese, "Ignore All"), "Ignorar todas");
    assert_eq!(catalogs.get(portuguese, "", "No suggestions"), Some("Sem sugestões"));
    assert_eq!(catalogs.tc(portuguese, RIBBON, "Add to Dictionary"), "Adicionar ao dicionário");
    assert_eq!(catalogs.t(portuguese, "Cancel"), "Cancelar");
}
