use super::super::in_place_edit::shared_span;
use super::super::{local_name, tokenize};
use super::*;
use crate::write::paragraphs::runs::View;

const ADDRESS: &str = r#"xlink:href="u""#;

fn tokens(content: &str) -> Option<Vec<Token>> {
    let ns = |n: &str| -> Option<&'static str> { Some(local_name(n.split_once(':')?.1)) };
    tokenize(content.as_bytes(), 0, content.len(), &ns).map(|(tokens, _)| tokens)
}

/// A link's tags are tokens with their own bytes; one in another, one that is not closed and an end alone are no text the writer maps. A `draw:a` is an object held whole.
#[test]
fn a_link_is_two_tokens_and_none_stands_in_another() {
    let content = format!("a<text:a {ADDRESS}>b</text:a>c<text:a/>");
    let found: Vec<&str> = tokens(&content)
        .unwrap()
        .iter()
        .filter_map(|t| if let Token::LinkOpen { bytes } | Token::LinkClose { bytes } = t { content.get(bytes.0..bytes.1) } else { None })
        .collect();
    assert_eq!(found, [format!("<text:a {ADDRESS}>").as_str(), "</text:a>", "<text:a/>", ""]);
    for refused in ["<text:a>b<text:a>c</text:a></text:a>", "<text:a>b", "b</text:a>", "<text:a>b<text:a/></text:a>"] {
        assert!(tokens(refused).is_none(), "{refused}");
    }
    let object = "a<draw:a><draw:frame/></draw:a>";
    assert_eq!(tokens(object).unwrap().last(), Some(&Token::Mark { bytes: (1, object.len()) }));
}

/// An edit of characters inside a link is one in place but where the rule of links says otherwise: at either end of it, over all of it, and typed so that it reads as typed before it.
#[test]
fn an_edit_in_place_leaves_a_link_what_the_rule_gives_it() {
    let tokens = tokens("See <text:a>this page</text:a> first").unwrap();
    let view = |chars: &str| View { chars: chars.to_owned(), ..View::default() };
    let old = view("See this page first");
    for (new, token, stays) in [
        ("See this web page first", 2, true),
        ("See my page first", 2, true),
        ("See this pages first", 2, false),
        ("See tthis page first", 2, false),
        ("See  first", 2, false),
        ("See my site ok first", 2, false),
        ("See this page now", 4, true),
        ("Read this page first", 0, true),
    ] {
        let new = view(new);
        assert_eq!(stays_in_place(&tokens, token, &shared_span(&old, &new), (&old.chars, &new.chars)), stays, "{}", new.chars);
    }
}
