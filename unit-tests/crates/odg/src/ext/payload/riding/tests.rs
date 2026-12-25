use super::*;
use crate::ext::payload::encode;
use std::sync::Arc;

/// A text rides beside its rows but where it is long and the reader reads it as one run: a marker of another row or a letter of another script gives it more runs than its markup says.
#[test]
fn a_long_text_rides_when_its_markers_or_letters_make_more_than_one_run() {
    let long = "a".repeat(MOST_ITEM_BYTES / 8 + 1);
    let text = |parts: Vec<TextPart>| Text { parts, ..Text::default() };
    let chars = |s: &str| TextPart::Chars(Arc::from(s));
    assert_eq!(Riding::of(&text(vec![TextPart::Cp(0), chars("ab")])), Riding::Beside);
    assert_eq!(Riding::of(&text(vec![TextPart::Pp(0), TextPart::Cp(0), chars(&long)])), Riding::Unneeded);
    assert_eq!(Riding::of(&text(vec![TextPart::Cp(1), chars(&long)])), Riding::Beside);
    assert_eq!(Riding::of(&text(vec![chars(&long), TextPart::Pp(2), chars("b")])), Riding::Beside);
    assert_eq!(Riding::of(&text(vec![chars(&long), chars("漢")])), Riding::Beside);
    assert_eq!(Tier2::text_bytes(&text(vec![chars("ab"), TextPart::Cp(1), chars("漢")])), 5);
}

/// The markup gives a field of a long text back as its characters alone, so the text rides while an attribute holds it. Past that its rows ride without it, as those of any text of one run do.
#[test]
fn a_long_text_of_one_run_rides_for_its_field() {
    let text = |long: usize| Text {
        parts: vec![TextPart::Chars(Arc::from("a".repeat(long))), TextPart::Fld { ix: 0, text: Arc::from("1") }],
        ..Text::default()
    };
    let (short, long) = (text(MOST_ITEM_BYTES / 8 + 1), text(MOST_ITEM_BYTES));
    assert_eq!([&short, &long].map(Riding::of), [Riding::Beside, Riding::Unneeded]);
    assert_eq!([&short, &long].map(text_rides), [true, false]);
}

/// A text rides up to the last byte an attribute holds, and one byte more leaves its rows to the markup: short of it by its characters, by what they are escaped as, and by its markers alone.
#[test]
fn a_text_rides_up_to_what_an_attribute_holds() {
    let text = |parts: Vec<TextPart>| Text { parts, ..Text::default() };
    let chars = |s: String| TextPart::Chars(Arc::from(s));
    let bytes = |t: &Text| text_fragment(t).unwrap().len();
    let around = bytes(&text(vec![TextPart::Cp(1), chars("a".to_owned())])) - 1;
    for (letter, long) in [("a", 1), ("&", 5)] {
        let full = |more: usize| {
            text(vec![
                TextPart::Cp(1),
                chars(letter.repeat((MOST_ITEM_BYTES - around) / long) + &"a".repeat((MOST_ITEM_BYTES - around) % long + more)),
            ])
        };
        assert_eq!((bytes(&full(0)), Riding::of(&full(0))), (MOST_ITEM_BYTES, Riding::Beside), "{letter}");
        assert_eq!((bytes(&full(1)), Riding::of(&full(1))), (MOST_ITEM_BYTES + 1, Riding::TooLong), "{letter}");
        assert!(
            encode(&Tier2 { text: Some(full(0)), ..Tier2::default() }).is_ok() && encode(&Tier2 { text: Some(full(1)), ..Tier2::default() }).is_err()
        );
    }
    let markers = |n: u32| text((0..n).flat_map(|k| [TextPart::Cp(k % 2), chars("a".to_owned())]).collect());
    assert_eq!([markers(1_000), markers(60_000)].map(|t| Riding::of(&t)), [Riding::Beside, Riding::TooLong]);
}
