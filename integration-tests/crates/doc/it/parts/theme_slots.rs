//! What each colour slot of a theme part reads.

use diacraft_color::{Rgba, SchemeSlot};
use diacraft_doc::Theme;

/// A mapped name (`bg1`, `tx1`, `bg2`, `tx2`) gives the colour of the slot it stands for, and `phClr`, which stands for no slot of the part, gives none.
#[test]
#[expect(clippy::cast_possible_truncation, reason = "the scheme has twelve slots")]
fn aliases_read_their_slot() {
    let mut theme = Theme::default();
    for (i, slot) in theme.slots.iter_mut().enumerate() {
        *slot = Some(Rgba::rgb(i as u8, 0, 0));
    }
    let read = |slot| theme.slot_colour(slot);
    assert_eq!(read(SchemeSlot::Bg1), read(SchemeSlot::Lt1));
    assert_eq!(read(SchemeSlot::Tx1), read(SchemeSlot::Dk1));
    assert_eq!(read(SchemeSlot::Bg2), read(SchemeSlot::Lt2));
    assert_eq!(read(SchemeSlot::Tx2), read(SchemeSlot::Dk2));
    assert_eq!(read(SchemeSlot::Accent3), Some(Rgba::rgb(6, 0, 0)));
    assert_eq!(read(SchemeSlot::PhClr), None);
}
