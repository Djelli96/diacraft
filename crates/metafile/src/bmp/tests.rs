use super::*;

/// A header of `size` bytes for a bitmap of 1 by 1 at `bits`, with its compression and the colours it uses, and `after` bytes behind it.
fn dib(size: u32, bits: u16, compression: u32, colours: u32, after: usize) -> Vec<u8> {
    let mut out = vec![0u8; size as usize + after];
    out[..4].copy_from_slice(&size.to_le_bytes());
    if size == 12 {
        out[4..12].copy_from_slice(&[1, 0, 1, 0, 1, 0, bits.to_le_bytes()[0], 0]);
        return out;
    }
    for (at, value) in [(4, 1), (8, 1), (16, compression), (32, colours)] {
        out[at..at + 4].copy_from_slice(&u32::to_le_bytes(value));
    }
    out[12] = 1;
    out[14..16].copy_from_slice(&bits.to_le_bytes());
    out
}

fn pixels(dib: &[u8]) -> Option<u32> {
    let header = bmp_file_header(dib)?;
    assert_eq!(&header[..2], b"BM");
    assert_eq!(u32::from_le_bytes([header[2], header[3], header[4], header[5]]) as usize, dib.len() + 14);
    assert_eq!(header[6..10], [0; 4]);
    Some(u32::from_le_bytes([header[10], header[11], header[12], header[13]]))
}

#[test]
fn the_pixels_start_after_the_header_the_masks_and_the_colour_table() {
    assert_eq!(pixels(&dib(40, 24, 0, 0, 4)), Some(54));
    assert_eq!(pixels(&dib(40, 1, 0, 0, 12)), Some(62), "two colours");
    assert_eq!(pixels(&dib(40, 8, 0, 3, 16)), Some(66), "the three it says it uses");
    assert_eq!(pixels(&dib(40, 32, 3, 0, 16)), Some(66), "three masks");
    assert_eq!(pixels(&dib(40, 32, 6, 0, 20)), Some(70), "four masks");
    assert_eq!(pixels(&dib(124, 32, 0, 0, 4)), Some(138));
    assert_eq!(pixels(&dib(12, 24, 0, 0, 4)), Some(26));
    assert_eq!(pixels(&dib(12, 1, 0, 0, 10)), Some(32), "two colours of three bytes");
}

#[test]
fn bytes_with_no_whole_header_get_none() {
    assert_eq!(bmp_file_header(&[]), None);
    assert_eq!(bmp_file_header(&[40, 0, 0, 0]), None);
    assert_eq!(bmp_file_header(&dib(40, 8, 0, 0, 4)), None, "a table of 256 colours that is not there");
    assert_eq!(bmp_file_header(&dib(16, 24, 0, 0, 64)), None);
    assert_eq!(bmp_file_header(&[0xFF; 64]), None);
}
