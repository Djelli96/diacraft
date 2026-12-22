use super::*;

fn kinds(s: &str) -> Vec<String> {
    let mut lexer = Lexer::new(s);
    let mut out = Vec::new();
    while let Some(tok) = lexer.next() {
        out.push(match tok {
            Tok::Text(t) => format!("text:{t}"),
            Tok::Start => format!("start:{}{}", lexer.tag().name, if lexer.tag().self_close { "/" } else { "" }),
            Tok::End(n) => format!("end:{n}"),
            Tok::Skip => "skip".to_owned(),
        });
    }
    out
}

#[test]
fn text_tags_and_ends_come_out_in_order() {
    assert_eq!(kinds("a<b>c</b>d<br/>e"), ["text:a", "start:b", "text:c", "end:b", "text:d", "start:br/", "text:e"]);
    assert_eq!(kinds("<DIV Class=x>y</DIV >"), ["start:DIV", "text:y", "end:DIV"]);
}

#[test]
fn a_less_than_that_starts_nothing_is_a_character() {
    assert_eq!(kinds("a < b <3 <"), ["text:a ", "text:<", "text: b ", "text:<", "text:3 ", "text:<"]);
    assert_eq!(kinds("</ x>y"), ["skip", "text:y"], "an end tag with no name is a bogus comment");
}

#[test]
fn comments_declarations_and_instructions_are_skipped() {
    assert_eq!(kinds("a<!-- x -- y -->b<!DOCTYPE html>c<?php x ?>d"), ["text:a", "skip", "text:b", "skip", "text:c", "skip", "text:d"]);
    assert_eq!(kinds("a<!-- never closed <b>x</b>"), ["text:a", "skip"]);
    assert_eq!(kinds("a<!-->b<!--->c<!---->d<!----->e"), ["text:a", "skip", "text:b", "skip", "text:c", "skip", "text:d", "skip", "text:e"]);
}

#[test]
fn a_tag_with_no_end_and_a_quote_never_closed_are_dropped_with_the_rest() {
    assert_eq!(kinds("a<b"), ["text:a", "skip"]);
    assert_eq!(kinds("a<b class=\"x>y"), ["text:a", "skip"]);
    assert_eq!(kinds("a</b"), ["text:a", "skip"]);
    assert_eq!(kinds("a<b c='d'"), ["text:a", "skip"]);
}

#[test]
fn attributes_are_read_with_quotes_without_and_with_no_value() {
    let mut lexer = Lexer::new("<font face = 'A B' size=5 COLOR=\"#fff\" hidden = x/y data-x style>");
    assert!(matches!(lexer.next(), Some(Tok::Start)));
    let tag = lexer.tag();
    assert_eq!(tag.attr("face"), Some("A B"));
    assert_eq!(tag.attr("SIZE"), Some("5"));
    assert_eq!(tag.attr("color"), Some("#fff"));
    assert_eq!(tag.attr("hidden"), Some("x/y"));
    assert_eq!(tag.attr("data-x"), Some(""));
    assert_eq!(tag.attr("style"), Some(""));
    assert_eq!(tag.attr("href"), None);
    assert!(!tag.self_close);
}

#[test]
fn the_first_attribute_of_a_name_wins_and_only_sixteen_are_kept() {
    let mut lexer = Lexer::new("<a x=1 x=2 a3 a4 a5 a6 a7 a8 a9 a10 a11 a12 a13 a14 a15 a16 late=1>");
    assert!(matches!(lexer.next(), Some(Tok::Start)));
    assert_eq!(lexer.tag().attr("x"), Some("1"));
    assert_eq!(lexer.tag().attr("a16"), Some(""));
    assert_eq!(lexer.tag().attr("late"), None, "past the sixteenth");
    assert!(lexer.next().is_none(), "but the tag ended where it ends");
}

#[test]
fn the_tag_the_lexer_keeps_is_the_last_ones_and_holds_nothing_of_the_one_before() {
    let mut lexer = Lexer::new("<a href=1><b>");
    lexer.next();
    assert_eq!(lexer.tag().attr("href"), Some("1"));
    lexer.next();
    assert_eq!((lexer.tag().name, lexer.tag().attr("href")), ("b", None));
}

#[test]
fn a_stray_equals_slash_and_quote_do_not_stop_the_walk() {
    assert_eq!(kinds("<b = x>t</b>"), ["start:b", "text:t", "end:b"]);
    assert_eq!(kinds("<b / x>t"), ["start:b", "text:t"]);
    assert_eq!(kinds("<b a=\"x\"\"y\">t"), ["start:b", "text:t"]);
    assert_eq!(kinds("<br/><br />"), ["start:br/", "start:br/"]);
}

#[test]
fn raw_text_runs_to_its_end_tag_and_to_the_end_without_one() {
    let mut lexer = Lexer::new("<script>x</scriptx>y</SCRIPT >z");
    assert!(matches!(lexer.next(), Some(Tok::Start)));
    lexer.skip_raw_text("script");
    assert!(matches!(lexer.next(), Some(Tok::Text("z"))), "an end tag whose name goes on is not the end");
    let mut lexer = Lexer::new("<script>x</script");
    lexer.next();
    lexer.skip_raw_text("script");
    assert!(lexer.next().is_none());
    let mut lexer = Lexer::new("<script>x</scrip>y");
    lexer.next();
    lexer.skip_raw_text("script");
    assert!(lexer.next().is_none(), "no end tag: the rest goes");
}

#[test]
fn a_hundred_thousand_unclosed_scripts_are_one_walk() {
    // 100,000 `<script` with no `>`: the first tag has no end, so it takes all the rest.
    let s = "<script".repeat(100_000);
    let mut lexer = Lexer::new(&s);
    assert!(matches!(lexer.next(), Some(Tok::Skip)));
    assert!(lexer.next().is_none());
    // And with a `>`: the raw text of the first takes the rest in one search.
    let s = "<script>".repeat(100_000);
    let mut lexer = Lexer::new(&s);
    assert!(matches!(lexer.next(), Some(Tok::Start)));
    lexer.skip_raw_text("script");
    assert!(lexer.next().is_none());
}

#[test]
fn multibyte_text_is_sliced_only_at_the_marks() {
    assert_eq!(kinds("\u{e9}<b>\u{4e2d}</b>\u{1F600}"), ["text:\u{e9}", "start:b", "text:\u{4e2d}", "end:b", "text:\u{1F600}"]);
    assert_eq!(kinds("<b \u{e9}=\u{4e2d}>"), ["start:b"]);
    assert_eq!(kinds("<\u{e9}>"), ["text:<", "text:\u{e9}>"]);
}
