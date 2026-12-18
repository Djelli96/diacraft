use super::turns_text_round;

#[test]
fn the_characters_that_turn_text_round_and_the_two_noncharacters_are_told() {
    for c in ['\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}', '\u{fffe}', '\u{ffff}'] {
        assert!(turns_text_round(c), "U+{:04X}", u32::from(c));
    }
    for c in ['a', '\u{2029}', '\u{2065}', '\u{206a}', '\u{fffd}'] {
        assert!(!turns_text_round(c), "U+{:04X}", u32::from(c));
    }
}
