use serde_json::json;

use super::*;

#[test]
fn a_shapes_text_is_its_characters_without_markers() {
    let mut s = diacraft_engine::Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let id = s.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 3.0, "y": 3.0})).unwrap()["id"].as_u64().unwrap() as u32;
    assert_eq!(plain_text(s.document().unwrap(), page, id), "");
    s.execute("shape.set_text", &json!({"id": id, "text": "Start\nHere", "page": page})).unwrap();
    assert_eq!(plain_text(s.document().unwrap(), page, id), "Start\nHere");
    assert_eq!(plain_text(s.document().unwrap(), page, 999), "");
}

#[test]
fn the_changed_range_leaves_the_common_prefix_and_suffix_alone() {
    assert_eq!(changed_range("abcd", "abcd"), None);
    // One letter changed: the range is that letter.
    assert_eq!(changed_range("abcd", "abce"), Some((3, 4, "e".to_owned())));
    assert_eq!(changed_range("abcd", "aXcd"), Some((1, 2, "X".to_owned())));
    // Characters added and taken away, at the ends and in the middle.
    assert_eq!(changed_range("abcd", "abcde"), Some((4, 4, "e".to_owned())));
    assert_eq!(changed_range("abcd", "Xabcd"), Some((0, 0, "X".to_owned())));
    assert_eq!(changed_range("abcd", "ad"), Some((1, 3, String::new())));
    assert_eq!(changed_range("abcd", ""), Some((0, 4, String::new())));
    assert_eq!(changed_range("", "hi"), Some((0, 0, "hi".to_owned())));
    // The prefix and the suffix never overlap: one more of a repeated letter is one insertion.
    assert_eq!(changed_range("aa", "aaa"), Some((2, 2, "a".to_owned())));
    assert_eq!(changed_range("aaa", "aa"), Some((2, 3, String::new())));
    assert_eq!(changed_range("abab", "ababab"), Some((4, 4, "ab".to_owned())));
    // Characters are counted as characters, not bytes.
    assert_eq!(changed_range("h\u{e9}llo \u{1f600}!", "hello \u{1f600}!"), Some((1, 2, "e".to_owned())));
    assert_eq!(changed_range("\u{1f600}", "\u{1f601}"), Some((0, 1, "\u{1f601}".to_owned())));
}

#[test]
fn applying_the_range_to_the_old_characters_gives_the_new_ones() {
    let cases = [("abcd", "abce"), ("", "x"), ("xyz", ""), ("aXa", "aa"), ("one two", "one  two"), ("caf\u{e9}", "cafe\u{301}!"), ("aaaa", "aa")];
    for (old, new) in cases {
        let (start, end, text) = changed_range(old, new).unwrap();
        let chars: Vec<char> = old.chars().collect();
        let rebuilt: String = chars[..start].iter().collect::<String>() + &text + &chars[end..].iter().collect::<String>();
        assert_eq!(rebuilt, new, "{old:?} to {new:?} by {start}..{end} {text:?}");
    }
}

#[test]
fn what_a_file_cannot_carry_is_left_out_of_a_label_before_it_is_sent() {
    assert_eq!(storable("a\r\nb\u{1b}c\td\u{fffe}\u{ffff}"), "a\nbc\td");
    assert_eq!(storable("plain, \u{e9}\u{1f600}"), "plain, \u{e9}\u{1f600}");
}
