use super::{Charset, Lexer, Token, html_length, numeral_length};

fn words(text: &str) -> Vec<Token> {
    let mut lexer = Lexer::new(text.as_bytes(), Charset::Utf8);
    let mut found = Vec::new();
    loop {
        match lexer.next().unwrap().0 {
            Token::Eof => return found,
            word => found.push(word),
        }
    }
}

fn bare(text: &str) -> Token {
    Token::Bare(text.to_owned())
}

#[test]
fn a_numeral_is_the_longest_match() {
    for (text, length) in
        [("12", 2), ("-1.5x", 4), (".5", 2), ("1.", 2), ("1.2.3", 3), ("-.5-", 3), ("-", 0), (".", 0), ("-.", 0), ("", 0), ("x1", 0), ("--1", 0)]
    {
        assert_eq!(numeral_length(text.as_bytes()), length, "{text}");
    }
}

#[test]
fn operators_and_numerals_are_told_apart() {
    assert_eq!(words("a--b->-1"), [bare("a"), Token::Edge(false), bare("b"), Token::Edge(true), bare("-1")]);
    assert_eq!(
        words("{[=:;,+]}"),
        [Token::LBrace, Token::LBracket, Token::Equals, Token::Colon, Token::Semicolon, Token::Comma, Token::Plus, Token::RBracket, Token::RBrace,]
    );
}

#[test]
fn a_string_keeps_every_backslash_the_language_does_not_read() {
    assert_eq!(words(r#""a\"b\\" "\n\x""#), [Token::Quoted(r#"a"b\\"#.to_owned()), Token::Quoted(r"\n\x".to_owned())]);
    assert_eq!(words("\"a\\\r\nb\\\rc\\\nd\ne\""), [Token::Quoted("abcd\ne".to_owned())], "a raw line end stays");
}

#[test]
fn an_html_string_ends_at_the_mark_that_balances_it() {
    for (text, length) in [
        ("<>", Some(2)),
        ("<a> b", Some(3)),
        ("<<b>x</b>>y", Some(10)),
        ("<<!-- > -->>", Some(12)),
        ("<<a t=\"x>y\">>", Some(13)),
        ("<<a t='>'>>", Some(11)),
        ("<it's>", Some(6)),
        ("<<a>", None),
        ("<<!-- x>", None),
        ("<<!-->>", None),
        ("<<a \">", None),
        ("<", None),
    ] {
        assert_eq!(html_length(text.as_bytes()), length, "{text}");
    }
}
