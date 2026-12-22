use super::read;
use crate::cursor::Cursor;
use crate::error::ErrorKind;
use crate::limits::MAX_LIST_BYTES;

fn pairs(body: &str) -> Vec<(String, String)> {
    let mut cursor = Cursor::new(body, 0);
    let pairs = read(&mut cursor).unwrap();
    assert_eq!(cursor.rest(), "", "the closing brace is taken");
    pairs.into_iter().map(|(key, value)| (key.to_owned(), value.into_owned())).collect()
}

#[test]
fn pairs_have_a_comma_or_a_line_end_between_them() {
    let wanted = [("shape".to_owned(), "db".to_owned()), ("label".to_owned(), "Two words".to_owned())];
    for body in [
        " shape: db, label: Two words }",
        "shape: db\n label: \"Two words\"\n}",
        "\"shape\": 'db' , 'label': 'Two words',\n\n}",
        "shape:db,label:Two words}",
    ] {
        assert_eq!(pairs(body), wanted, "{body}");
    }
    assert_eq!(pairs("}"), []);
    assert_eq!(pairs(" animate: true }"), [("animate".to_owned(), "true".to_owned())]);
}

#[test]
fn a_text_in_quotes_may_hold_anything_and_run_over_lines() {
    for (body, value) in [
        ("label: \"a, b } c: d\" }", "a, b } c: d"),
        ("label: 'Two\n   lines' }", "Two\n   lines"),
        ("label: 'it''s' }", "it's"),
        ("label: \"say \\\"hi\\\" \\\\ a\\nb \\d\" }", "say \"hi\" \\ a\nb \\d"),
        ("label: \"\" }", ""),
    ] {
        assert_eq!(pairs(body), [("label".to_owned(), value.to_owned())], "{body}");
    }
}

#[test]
fn yaml_that_is_no_flat_pair_is_refused() {
    for body in
        ["a: [1, 2] }", "a: {b: c} }", "a: &x y }", "a: *x }", "a: !t y }", "a: |\n y }", "a: >\n y }", "a }", ": b }", "a: b", "a: \"b }", "a: 'b }"]
    {
        let refused = read(&mut Cursor::new(body, 0)).unwrap_err();
        assert_eq!(refused.kind, ErrorKind::Syntax, "{body}");
    }
}

#[test]
fn a_body_past_its_most_bytes_is_refused_in_words_that_name_it() {
    let refused = read(&mut Cursor::new(&format!("label: \"{}\" }}", "x".repeat(MAX_LIST_BYTES)), 0)).unwrap_err();
    assert_eq!(refused.kind, ErrorKind::TooLarge);
    assert!(refused.words.contains(&MAX_LIST_BYTES.to_string()), "{}", refused.words);
}
