use super::{is_html, text};

#[test]
fn markup_goes_and_what_ends_a_line_ends_a_paragraph() {
    let cases = [
        ("<html><b>A</b><br>B</html>", "A\nB"),
        ("<html>\n  <p>one\n two</p>\n  <p>three</p></html>", "one two\nthree"),
        ("<HTML><div><p>a</p></div>b<br/><BR />c", "a\nb\n\nc"),
        ("<html><head><title>no</title></head>x &amp; y &lt;z&gt; &#946;", "x & y <z> \u{3b2}"),
        ("<html><style>p > b { color: red }</style>shown", "shown"),
        ("<html>a<!-- <p>b</p> -->c", "ac"),
        ("<html>a<!-- never ends <br> b", "a"),
        ("<html>5 < 6", "5 < 6"),
        ("<html>a\u{a0}b", "a\u{a0}b"),
        ("<html></html>", ""),
    ];
    for (html, wanted) in cases {
        assert!(is_html(html), "{html}");
        assert_eq!(text(html), wanted, "{html}");
    }
}

#[test]
fn only_a_text_that_starts_as_a_page_is_markup() {
    assert!(is_html("\n <html>x"));
    for plain in ["", "<b>x</b>", "html", "a <html>", "<htm", "<\u{e9}\u{e9}\u{e9}\u{e9}>"] {
        assert!(!is_html(plain), "{plain}");
    }
}

#[test]
fn an_opening_block_starts_a_line_once() {
    let cases = [
        ("<html><body>Before<div>Inside</div>After</body></html>", "Before\nInside\nAfter"),
        ("<html><body>a<div><div>b</div></div>c</body></html>", "a\nb\nc"),
        ("<html><body>a<div></div><div>b</div></body></html>", "a\nb"),
    ];
    for (html, wanted) in cases {
        assert_eq!(text(html), wanted, "{html}");
    }
}

/// The work is one pass: a text of openings that never close is not searched again from each of them.
#[test]
fn unclosed_tags_and_comments_end_the_search() {
    assert_eq!(text(&format!("<html>{}", "<".repeat(200_000))).len(), 200_000);
    assert_eq!(text(&format!("<html>{}", "<!--".repeat(100_000))), "");
}
