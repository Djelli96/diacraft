//! The look through a document of HTML from outside a drawing: its body, the picture it carries itself, and whether it names one elsewhere.

use diacraft_mxfile::html::{Scan, scan_document};

#[test]
fn the_body_starts_after_the_head_and_the_first_data_picture_is_found() {
    let text = "<html><head><title>T</title></head><body><img src=\"http://x/y.png\"><IMG SRC=' data:image/png;base64,AAAA '>\
                <img src='data:image/gif;base64,BBBB'></body></html>";
    let scan = scan_document(text);
    assert!(scan.body.starts_with("<body>"), "{}", scan.body);
    assert_eq!(scan.picture, Some("data:image/png;base64,AAAA"));
    assert!(scan.elsewhere);
    let alone = scan_document("<p>words</p>");
    assert_eq!(alone, Scan { body: "<p>words</p>", picture: None, elsewhere: false });
}

#[test]
fn only_a_data_address_of_a_picture_in_base64_is_a_picture_and_hidden_markup_is_not_looked_at() {
    for (address, picture, elsewhere) in [
        ("data:image/png;base64,AAAA", true, false),
        ("DATA:IMAGE/PNG;BASE64,AAAA", true, false),
        ("data:image/svg+xml,%3Csvg%3E", false, true),
        ("data:text/html;base64,AAAA", false, true),
        ("data:image/png;base64", false, true),
        ("file:///etc/passwd", false, true),
        ("", false, false),
    ] {
        let text = format!("<img src=\"{address}\">");
        let scan = scan_document(&text);
        assert_eq!((scan.picture.is_some(), scan.elsewhere), (picture, elsewhere), "{address}");
    }
    let hidden = "<script><img src=data:image/png;base64,AAAA></script><style><img src=x></style><template><img src=y></template>\
                  <noscript><img src=z></noscript><!-- <img src=c> -->";
    assert_eq!(scan_document(hidden), Scan { body: hidden, picture: None, elsewhere: false });
}

#[test]
fn a_self_closing_script_still_runs_to_its_end_tag() {
    let text = "<script/><img src=\"data:image/png;base64,AAAA\"></script>";
    assert_eq!(scan_document(text), Scan { body: text, picture: None, elsewhere: false });
}

#[test]
fn an_external_picture_after_an_embedded_one_is_still_noticed() {
    let text = "<img src='data:image/png;base64,AAAA'><img src='http://x/y.png'>";
    let scan = scan_document(text);
    assert_eq!(scan.picture, Some("data:image/png;base64,AAAA"));
    assert!(scan.elsewhere);
}

#[test]
fn a_head_end_inside_hidden_markup_does_not_start_the_body() {
    for hidden in ["template", "noscript"] {
        let text = format!("<{hidden}></head></{hidden}><p>keep</p>");
        let scan = scan_document(&text);
        assert_eq!(scan.body, text, "{hidden}");
        assert!(scan.body.contains("keep"), "{hidden}");
    }
}

#[test]
fn a_hostile_document_is_looked_through_once() {
    for text in [
        "<script ".repeat(200_000),
        "<img ".repeat(200_000),
        "<!--".repeat(200_000),
        "</head>".repeat(100_000),
        format!("<img src=\"{}", "a".repeat(2_000_000)),
        "<template>".repeat(100_000),
    ] {
        let scan = scan_document(&text);
        assert!(scan.body.len() <= text.len());
    }
}
