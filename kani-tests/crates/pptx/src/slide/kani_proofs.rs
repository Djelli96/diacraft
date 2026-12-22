//! Kani proofs of where a picture sits and of the size of a title (`slide.rs`). Their list is in the crate's `kani_proofs.rs`.

use super::{PICTURE, TITLE_SIZE, centred, fit, nearest, title_size};
use crate::SLIDE_WIDTH;

/// For every length, a number or not, and every room up to the slide's width: a whole number from 1 to the room, and within half of a length that is between them.
#[kani::proof]
fn a_side_is_the_nearest_whole_number_in_its_room() {
    let length: f64 = kani::any();
    let most: u32 = kani::any();
    kani::assume((1..=SLIDE_WIDTH).contains(&most));
    let side = nearest(length, most);
    assert!(side >= 1 && side <= most);
    if length >= 1.0 && length <= f64::from(most) {
        let off = f64::from(side) - length;
        assert!(off >= -0.5 && off <= 0.5);
        kani::cover!(off == 0.5, "a half is rounded up");
    }
    kani::cover!(length.is_nan(), "a length that is no number");
    kani::cover!(length < 1.0 && side == 1, "a side too thin to be seen");
}

/// For every side that fits its room: it starts and ends in the room, and the space before and after it differ by at most 1.
#[kani::proof]
fn a_side_is_in_the_middle_of_its_room() {
    let (from, room, length): (u32, u32, u32) = (kani::any(), kani::any(), kani::any());
    kani::assume(from <= SLIDE_WIDTH && room <= SLIDE_WIDTH && length <= room);
    let start = centred(from, room, length);
    assert!(start >= from && start + length <= from + room);
    let (before, after) = (start - from, from + room - start - length);
    assert!(after == before || after == before + 1);
    kani::cover!(after == before + 1, "an odd space");
}

/// For every page with a size: the picture is in its area, at least 1 EMU each way, and fills the area one way.
#[kani::proof]
fn the_picture_of_any_page_is_in_its_area() {
    let (width, height): (f64, f64) = (kani::any(), kani::any());
    match fit((width, height)) {
        Some(area) => {
            assert!(area.cx >= 1 && area.cy >= 1);
            assert!(area.x >= PICTURE.x && area.x + area.cx <= PICTURE.x + PICTURE.cx);
            assert!(area.y >= PICTURE.y && area.y + area.cy <= PICTURE.y + PICTURE.cy);
            assert!(area.cx == PICTURE.cx || area.cy == PICTURE.cy);
            kani::cover!(area.cx < PICTURE.cx, "a tall page");
            kani::cover!(area.cy < PICTURE.cy, "a wide page");
        }
        None => {
            assert!(!(width > 0.0 && height > 0.0 && width < f64::INFINITY && height < f64::INFINITY));
            kani::cover!(true, "a page with no size");
        }
    }
}

/// For every length of a name: the size is never above the master's and never grows with the length.
#[kani::proof]
fn a_longer_title_is_never_larger() {
    let (shorter, longer): (usize, usize) = (kani::any(), kani::any());
    kani::assume(shorter <= longer);
    let size = |characters| title_size(characters).unwrap_or(TITLE_SIZE);
    assert!(size(longer) <= size(shorter) && size(shorter) <= TITLE_SIZE && size(longer) >= 1000);
    kani::cover!(size(longer) < size(shorter), "a smaller title");
}
