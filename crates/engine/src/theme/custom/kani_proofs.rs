//! Kani proof of the characters a custom colour set's name may hold ([`never_in_a_name`], the test [`check_set_name`] makes of each).
//!
//! The rest of `check_set_name` is left to the engine's tests: a name is not blank and has at most [`MAX_SET_NAME_CHARS`] characters. Its trim and its
//! count of a text's characters are past the solver's time, for 0 to 65 letters and for one character alike.

use super::*;

/// [`never_in_a_name`] for **every** character: it refuses the controls (below U+0020, and U+007F to U+009F), U+FFFE and U+FFFF, and nothing else; and
/// every character it lets through is one XML 1.0 can write (its `Char`), so a set's name never spoils the part that holds it.
#[kani::proof]
fn a_sets_name_takes_every_character_but_the_controls_and_every_one_it_takes_can_be_written_in_xml() {
    let c: char = kani::any();
    let code = u32::from(c);
    let refused = never_in_a_name(c);
    assert!(refused == ((code < 0x20) | (0x7F..=0x9F).contains(&code) | (code == 0xFFFE) | (code == 0xFFFF)));
    let xml = matches!(code, 0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x1_0000..=0x10_FFFF);
    assert!(refused | xml);
    kani::cover!(refused & (c == '\t'), "a tab, which XML could write, is refused");
    kani::cover!(refused & !xml, "a character XML cannot write");
    kani::cover!(!refused & (c == '\u{10FFFF}'), "the last character");
}
