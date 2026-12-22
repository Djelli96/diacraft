use serde_json::json;

use super::*;

fn of(tags: &[&str]) -> Kinds {
    let tags: Vec<Tag> = tags.iter().map(|t| lang::parse(t).expect("a tag")).collect();
    Kinds::of_languages(&tags)
}

#[test]
fn the_kinds_of_languages_are_their_scripts_and_directions() {
    assert_eq!(of(&["en-US", "de-DE", "ru-RU"]), Kinds::default());
    assert_eq!(of(&["ja-JP"]), Kinds { asian: true, complex: false, rtl: false });
    assert_eq!(of(&["zh-CN"]), Kinds { asian: true, complex: false, rtl: false });
    assert_eq!(of(&["ar-SA"]), Kinds { asian: false, complex: true, rtl: true });
    assert_eq!(of(&["he-IL"]), Kinds { asian: false, complex: true, rtl: true });
    assert_eq!(of(&["th-TH"]), Kinds { asian: false, complex: true, rtl: false });
    assert_eq!(of(&["en-US", "ko-KR", "fa-IR"]), Kinds { asian: true, complex: true, rtl: true });
}

/// A drawing's own kinds count as the languages' do, and each control asks for its own kind.
#[test]
fn a_drawing_adds_its_kinds_and_a_control_shows_with_its_kind() {
    let english = of(&["en-US"]);
    let drawing = english.with_drawing(&json!({"asian": false, "complex": true, "rtl": true}));
    assert_eq!(drawing, Kinds { asian: false, complex: true, rtl: true });
    assert_eq!(english.with_drawing(&json!({})), english);
    for direction in ["TextDirectionLeftToRight", "TextDirectionRightToLeft"] {
        assert!(!english.shows(direction) && drawing.shows(direction), "{direction}");
    }
    assert!(!drawing.shows("TextDirectionVertical") && of(&["ja-JP"]).shows("TextDirectionVertical"));
    assert!(english.shows("Bold") && english.shows("AlignLeft"), "the rest always show");
}
