use super::*;
use crate::lang::parse;

fn right_to_left(text: &str) -> bool {
    is_right_to_left(&parse(text).expect("a tag"))
}

#[test]
fn arabic_hebrew_and_the_like_are_right_to_left_and_the_others_are_not() {
    for tag in ["ar-SA", "he-IL", "fa-IR", "ur-PK", "dv-MV", "ps-AF", "yi", "uz-Arab", "pa-Arab"] {
        assert!(right_to_left(tag), "{tag}");
    }
    for tag in ["en-US", "de", "ja-JP", "zh-CN", "ru", "th-TH", "hi-IN", "uz", "pa-IN", "qaa", "x-none"] {
        assert!(!right_to_left(tag), "{tag}");
    }
}
