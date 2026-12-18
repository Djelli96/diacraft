use super::*;

fn with_signature(at: usize, signature: &[u8], start: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0u8; 88];
    bytes[..start.len()].copy_from_slice(start);
    bytes[at..at + signature.len()].copy_from_slice(signature);
    bytes
}

#[test]
fn a_picture_is_what_its_first_bytes_say() {
    for (bytes, want) in [
        (vec![0x89, b'P', b'N', b'G', 13], Some(Kind::Png)),
        (vec![0xFF, 0xD8, 0xFF], Some(Kind::Jpeg)),
        (b"GIF89a".to_vec(), Some(Kind::Gif)),
        (vec![0x49, 0x49, 0x2A, 0], Some(Kind::Tiff)),
        (vec![0x4D, 0x4D, 0, 0x2A], Some(Kind::Tiff)),
        (b"BM....".to_vec(), Some(Kind::Bmp)),
        (with_signature(40, b" EMF", &[1, 0, 0, 0]), Some(Kind::EnhancedMetafile)),
        (with_signature(40, b" EMF", &[2, 0, 0, 0]), None),
        (vec![1, 0, 9, 0, 0, 3], Some(Kind::WindowsMetafile)),
        (vec![2, 0, 9, 0], Some(Kind::WindowsMetafile)),
        (vec![0xD7, 0xCD, 0xC6, 0x9A], Some(Kind::WindowsMetafile)),
        (vec![40, 0, 0, 0], Some(Kind::Bitmap)),
        (vec![12, 0, 0, 0], Some(Kind::Bitmap)),
        (vec![41, 0, 0, 0], None),
        (vec![0; 8], None),
        (Vec::new(), None),
    ] {
        assert_eq!(Kind::of(&bytes), want, "{:02x?}", &bytes[..bytes.len().min(6)]);
    }
}

#[test]
fn a_word_for_another_kind_of_file_is_told_apart_from_either_metafile_word() {
    assert!(!misnamed(Kind::Png, Some("Bitmap"), Some("PNG")));
    assert!(misnamed(Kind::Jpeg, Some("Bitmap"), Some("PNG")));
    assert!(misnamed(Kind::Bmp, Some("Bitmap"), Some("PNG")));
    assert!(!misnamed(Kind::Bmp, Some("Bitmap"), None) && !misnamed(Kind::Bmp, Some("Bitmap"), Some("None")));
    assert!(!misnamed(Kind::Png, Some("Bitmap"), None), "no word names no other kind");
    assert!(misnamed(Kind::Png, Some("EnhMetaFile"), None));
    assert!(misnamed(Kind::EnhancedMetafile, Some("Bitmap"), None));
    assert!(!misnamed(Kind::EnhancedMetafile, Some("MetaFile"), None) && !misnamed(Kind::EnhancedMetafile, Some("EnhMetaFile"), None));
}
