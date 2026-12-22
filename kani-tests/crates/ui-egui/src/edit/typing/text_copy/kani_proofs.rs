//! Where a character of a box of a shape is among those a drawing stores, on short texts of letters of one and of two
//! bytes and characters a drawing does not store.
//!
//! **Not proved here:** `agrees` (texts of symbolic letters of one and two bytes ran out of 20 GB even with the text before concrete). Its unit tests hold it.
use super::*;

/// `stored_place` for every place from 0 to 4 in a text of three characters (letters of one and two bytes, a carriage return, a control, U+FFFE): the count of characters before the place that a drawing stores; never down
/// from one place to the next; never past the count of characters stored. One harness for each text (`stored` says which of its characters a drawing stores): a
/// text of symbolic characters ran past 300 s.
macro_rules! places {
    ($name:ident, $text:literal, $stored:expr) => {
        #[kani::proof]
        #[kani::unwind(8)]
        fn $name() {
            let stored: [bool; 3] = $stored;
            let at: usize = kani::any();
            kani::assume(at <= 4);
            let got = stored_place($text, at);
            let before = stored.iter().take(at).filter(|&&kept| kept).count();
            assert!(got == before);
            assert!(got <= stored_place($text, at + 1));
            assert!(got <= storable($text).chars().count());
            kani::cover!(at == 3, "the place at the text's end");
        }
    };
}

places!(a_place_counts_the_letters_before_it_and_not_a_carriage_return, "a\ré", [true, false, true]);
places!(a_place_counts_the_letters_before_it_and_not_a_control_or_u_fffe, "\u{1}é\u{fffe}", [false, true, false]);
places!(a_place_counts_nothing_before_it_in_a_text_a_drawing_drops, "\r\u{1}\u{fffe}", [false, false, false]);
places!(a_place_counts_every_character_before_it_in_a_text_a_drawing_stores, "aéa", [true, true, true]);
