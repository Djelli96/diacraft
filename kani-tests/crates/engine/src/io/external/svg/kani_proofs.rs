//! The mark of Copy Page as Picture on a pasted SVG's root, on bytes the clipboard gives, which are hostile.
//!
//! **Not proved here:** inputs longer than the array below (the search is a window over the bytes, and its cost grows with their count), so the cut at
//! [`ROOT_SCAN`] bytes is held by the unit tests, not here; and `mark_page_picture` with `is_page_picture` (the 28-byte attribute searched for in a marked
//! text of symbolic bytes ran out of 20 GB even for a text of six bytes).
use super::*;

/// Where the root starts, for **every** text of ten bytes: `Some(i)` is the first `<svg` in it, and the byte after it is a blank, `>` or `/`; `None` when the first
/// `<svg` is followed by another byte or there is none.
#[kani::proof]
#[kani::unwind(12)]
fn the_root_of_an_svg_is_its_first_svg_tag_and_is_followed_by_a_blank_or_the_tags_end() {
    let svg: [u8; 10] = kani::any();
    let first = (0..=svg.len() - 4).find(|&i| svg[i..i + 4] == *b"<svg");
    match root_start(&svg) {
        Some(i) => {
            assert!(first == Some(i));
            assert!(matches!(svg.get(i + 4), Some(b' ' | b'\t' | b'\r' | b'\n' | b'>' | b'/')));
            kani::cover!(i == 0, "a root at the start");
            kani::cover!(i == 5, "a root after five bytes");
        }
        None => {
            assert!(first.is_none_or(|i| !matches!(svg.get(i + 4), Some(b' ' | b'\t' | b'\r' | b'\n' | b'>' | b'/'))));
            kani::cover!(first.is_some(), "a first <svg that is no root");
            kani::cover!(first.is_none(), "no <svg");
        }
    }
}
