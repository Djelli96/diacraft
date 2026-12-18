//! What a save as `.odg` says of the data a comment kept from another format (`odg_words`).

use std::sync::Arc;

use diacraft_doc::{Comment, CommentAuthor, Comments, Document, RawAttrs};

use super::odg_words;

/// A document with one author and one comment, the comment holding the attributes `raw`.
fn with_comment(raw: &[(&str, &str)]) -> Document {
    let author = CommentAuthor { id: 1, name: Arc::from("Ada"), initials: Arc::from("A"), raw: RawAttrs::new() };
    let comment = Comment {
        id: 1,
        parent: None,
        page: 1,
        shape: None,
        author: 1,
        text: Arc::from("Hallo"),
        date: Arc::from("2031-03-07T20:05:09Z"),
        edit_date: None,
        done: false,
        raw: RawAttrs::from_pairs(raw.iter().copied()),
    };
    let mut doc = Document::new_blank();
    doc.comments = Comments::from_parts(None, RawAttrs::new(), vec![author], vec![comment]).unwrap();
    doc
}

#[test]
fn a_prefixed_attribute_of_a_vsdx_comment_is_named_among_what_an_odg_file_lacks() {
    for kept in [("xml:lang", "de-DE"), ("x:mark", "m"), ("ResolutionID", "r1")] {
        let words = odg_words(&with_comment(&[kept])).unwrap_or_else(|| panic!("{kept:?} is not named"));
        assert!(words.contains("the kind and other attributes of 1 comment"), "{words}");
    }
}

#[test]
fn what_an_odg_file_keeps_of_an_annotation_is_not_named() {
    let kept = [("svg:x", "1in"), ("svg:y", "2in"), ("svg:width", "3in"), ("svg:height", "1in"), ("office:display", "true"), ("office:name", "a")];
    assert_eq!(odg_words(&with_comment(&kept)), None);
    // The plain kind every comment DiaCraft makes has, and the declaration of a prefix, are no data.
    assert_eq!(odg_words(&with_comment(&[("AutoCommentType", "0"), ("xmlns:x", "urn:example:x")])), None);
}

#[test]
fn a_comment_with_one_attribute_of_each_sort_counts_once() {
    let words = odg_words(&with_comment(&[("xml:lang", "de"), ("x:mark", "m"), ("AutoCommentType", "2")])).unwrap();
    assert!(words.contains("the kind and other attributes of 1 comment:"), "{words}");
}
