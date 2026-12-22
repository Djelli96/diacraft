//! The file header a packed bitmap is given, over any bitmap of 64 bytes whose header is one of the two sizes that are not looked at anywhere else, or the usual one.

use super::bmp_file_header;

/// The header counts the bytes there are, and its pixels start inside them and after the bitmap's own header.
fn check(dib: &[u8; 64], size: u8) {
    if let Some(header) = bmp_file_header(dib) {
        let number = |at: usize| u32::from_le_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]]);
        assert!(header[0] == b'B' && header[1] == b'M' && number(2) == 78 && number(6) == 0);
        assert!(number(10) >= 14 + u32::from(size) && number(10) <= 78);
    }
}

#[kani::proof]
#[kani::unwind(20)]
fn a_core_bitmap_s_pixels_start_inside_it() {
    let mut dib: [u8; 64] = kani::any();
    dib[..4].copy_from_slice(&[12, 0, 0, 0]);
    check(&dib, 12);
    kani::cover!(bmp_file_header(&dib).is_some(), "a header");
    kani::cover!(bmp_file_header(&dib).is_none(), "a colour table past the end");
}

#[kani::proof]
#[kani::unwind(20)]
fn a_bitmap_s_pixels_start_inside_it() {
    let mut dib: [u8; 64] = kani::any();
    dib[..4].copy_from_slice(&[40, 0, 0, 0]);
    check(&dib, 40);
    kani::cover!(bmp_file_header(&dib).is_some(), "a header");
    kani::cover!(bmp_file_header(&dib).is_none(), "a colour table past the end");
}
