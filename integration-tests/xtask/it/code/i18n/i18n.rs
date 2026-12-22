//! `cargo xtask i18n`: the literals a source scanner sees, the rows of the list, and the check that the ribbon's words go through the lookup.

use xtask::i18n::extract::{self, Rows};
use xtask::i18n::source::{literals, test_modules};
use xtask::i18n::{self, lint};

const RIBBON: &str = "crates/ui-egui/src/ribbon/example.rs";

fn source(path: &str, text: &str) -> Vec<(String, String)> {
    vec![(path.to_owned(), text.to_owned())]
}

fn keys(rows: &Rows) -> Vec<(&str, &str)> {
    rows.keys().map(|(c, e)| (c.as_str(), e.as_str())).collect()
}

fn problems(text: &str, allow: &str) -> Vec<String> {
    lint::problems(&source(RIBBON, text), allow)
}

#[test]
fn a_literal_is_seen_with_its_call_argument_and_field() {
    let found = literals(r#"fn f() { c("Paste", 1).g(n_!("Paste all")); Tab { label: "Home", key: "H" }; }"#);
    let at = |text: &str| found.iter().find(|l| l.text == text).map(|l| (l.callee().to_owned(), l.call().map(|c| c.arg), l.field.clone()));
    assert_eq!(at("Paste"), Some(("c".to_owned(), Some(0), None)));
    assert_eq!(at("Paste all"), Some(("n_!".to_owned(), Some(0), None)));
    assert_eq!(at("Home"), Some(("Tab".to_owned(), Some(0), Some("label".to_owned()))));
    assert_eq!(at("H"), Some(("Tab".to_owned(), Some(1), Some("key".to_owned()))));
}

#[test]
fn comments_characters_raw_strings_and_test_code_are_read_as_rust_reads_them() {
    let text = r##"
        // "a comment" 'c'
        /* "a block" /* nested */ "still a comment" */
        const A: char = '"';
        const B: &str = r#"{"op":"x"}"#;
        const C: &str = "a \"quoted\" word\n\u{2026}";
        #[cfg(test)]
        const D: &str = "a test constant";
        #[cfg(test)]
        mod tests {
            fn t() { assert_eq!("inside a test", "x"); }
        }
        const E: &str = "after the tests";
    "##;
    let found: Vec<String> = literals(text).into_iter().map(|l| l.text).collect();
    assert_eq!(found, [r#"{"op":"x"}"#, "a \"quoted\" word\n\u{2026}", "after the tests"]);
}

#[test]
fn a_module_behind_cfg_test_or_kani_is_test_code() {
    let text = "mod a; #[cfg(test)] mod spec_rows; #[cfg(kani)] pub(crate) mod proofs; #[cfg(test)] mod inline { fn f() {} } #[cfg(unix)] mod b;";
    assert_eq!(test_modules(text), ["spec_rows", "proofs"]);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    let read = i18n::read_sources(root).unwrap();
    let held = |name: &str| read.iter().any(|(path, _)| path.ends_with(name));
    assert!(held("ribbon/keytips.rs") && !held("keytips/spec_rows.rs") && !held("keytips/kani_k23.rs"), "test modules are not read");
}

#[test]
fn the_list_takes_the_context_from_the_macro_or_the_file_and_the_note_from_the_comment() {
    let text = r#"
        fn f() {
            n_!("Paste");
            // i18n: the verb
            tc!("ribbon", "Paste");
            tc!("page", "Paste");
            tl!("Cut");
            nc_!("menu", "Copy\tnow");
            log("not listed");
        }
    "#;
    let rows = extract::rows(&source(RIBBON, text)).unwrap();
    assert_eq!(keys(&rows), [("menu", "Copy\tnow"), ("page", "Paste"), ("ribbon", "Cut"), ("ribbon", "Paste")]);
    let paste = &rows[&("ribbon".to_owned(), "Paste".to_owned())];
    assert_eq!(paste.places.iter().collect::<Vec<_>>(), [RIBBON]);
    assert_eq!(paste.notes.iter().collect::<Vec<_>>(), ["the verb"]);
    assert_eq!(keys(&extract::rows(&source("crates/ui-egui/src/find_dialog.rs", r#"fn f() { tl!("Find"); }"#)).unwrap()), [("", "Find")]);
    let table = extract::table(&rows);
    assert!(table.lines().any(|l| l == format!("menu\tCopy\\tnow\t{RIBBON}\t")), "{table}");
}

#[test]
fn a_word_of_the_ribbon_outside_a_macro_is_a_problem_and_an_id_a_key_or_an_allowed_line_is_not() {
    let fine = r#"
        fn f() {
            c("Paste", 1).k("P").g(n_!("Paste")).cmd("window.pasteSpecial");
            g("Clipboard", n_!("Clipboard"));
            app.note("ribbon.Home.fold", "PageSize", format!("palette.{key}.more"), r"{}", "Ctrl+V", "0%", "25");
        }
    "#;
    assert_eq!(problems(fine, ""), Vec::<String>::new());
    for words in [
        "fn f() { c(\"Paste\", 1).g(\"Paste\"); }",
        "fn f() { g(\"Font\", \"Font\"); }",
        "fn f() { label(\"No font here\"); }",
        "fn f() { x(1).l(\"DiaCraft\"); }",
    ] {
        let found = problems(words, "");
        assert_eq!(found.len(), 1, "{words}: {found:?}");
        assert!(found[0].contains(RIBBON) && found[0].contains("is not looked up"), "{found:?}");
    }
    let allowed = format!("# why\n{RIBBON} :: fn f() {{ label(\"No font here\"); }}\n");
    assert_eq!(problems("fn f() { label(\"No font here\"); }", &allowed), Vec::<String>::new());
    let unused = problems(fine, &allowed);
    assert_eq!(unused.len(), 1);
    assert!(unused[0].contains("covers no line"), "{unused:?}");
}

#[test]
fn a_file_outside_the_ribbon_is_not_judged() {
    let found = lint::problems(&source("crates/ui-egui/src/find_dialog.rs", r#"fn f() { label("Find what"); }"#), "");
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn a_count_cannot_be_listed_yet() {
    let error = extract::rows(&source(RIBBON, r#"fn f() { tn!(n, "{n} shape", "{n} shapes"); }"#)).unwrap_err();
    assert!(error.contains("counts"), "{error}");
}

/// The committed list is what the source makes, and no word of the ribbon or of Options, Language is written outside a macro.
#[test]
fn the_tree_passes() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace");
    i18n::check(root).unwrap();
    let list = std::fs::read_to_string(root.join(i18n::LIST)).unwrap();
    for row in ["ribbon\tHome\t", "ribbon\tPaste\t", "ribbon\tClipboard\t", "ribbon\tDisplay language\t"] {
        assert!(list.lines().any(|line| line.starts_with(row)), "the list holds `{row}`");
    }
}
