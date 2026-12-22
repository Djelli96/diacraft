use super::*;

/// A compound file as R9 asks one to be: the header, and a root entry of the class.
pub(crate) fn compound(class: [u8; 16]) -> Vec<u8> {
    let mut bytes = vec![0u8; 1536];
    bytes[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    bytes[0x1A..0x1C].copy_from_slice(&3u16.to_le_bytes());
    bytes[0x1C..0x1E].copy_from_slice(&0xFFFEu16.to_le_bytes());
    bytes[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    bytes[0x30..0x34].copy_from_slice(&1u32.to_le_bytes());
    // Sector 1 starts at 1024: the root entry.
    bytes[1024 + 0x42] = 5;
    bytes[1024 + 0x50..1024 + 0x60].copy_from_slice(&class);
    bytes
}

/// V1 of the spec: the class of a compound file is the root's CLSID, written as the number it is and not as its bytes.
#[test]
fn the_class_of_a_compound_file_is_its_roots_clsid_in_the_form_writes() {
    let class = [0xDE, 0xC0, 0xA0, 0xD1, 0x01, 0x00, 0x00, 0x40, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0xBE, 0xEF];
    assert_eq!(compound_class(&compound(class)), Some(Some("D1A0C0DE-0001-4000-8000-00000000BEEF".to_owned())));
    assert_eq!(compound_class(&compound([0; 16])), Some(None), "a null class is left out");
    // Not a compound file: a ZIP, a short file, a header with the wrong shift for its version, a directory sector past the end, a root entry of another type.
    let mut bad = compound(class);
    assert!(compound_class(b"PK\x03\x04").is_none() && compound_class(&bad[..511]).is_none());
    bad[0x1E] = 12;
    assert!(compound_class(&bad).is_none(), "version 3 with sector shift 12");
    let mut far = compound(class);
    far[0x30..0x34].copy_from_slice(&99u32.to_le_bytes());
    assert!(compound_class(&far).is_none(), "a directory sector past the end");
    let mut kind = compound(class);
    kind[1024 + 0x42] = 2;
    assert!(compound_class(&kind).is_none(), "a root entry of another type");
}

/// A target is resolved from the folder of its source, `..` and `.` taken out, and an absolute one as it is; a path that leaves the root is none.
#[test]
fn a_relationship_target_is_resolved_from_the_folder_of_its_source() {
    assert_eq!(resolve("/visio/pages/page1.xml", "../embeddings/oleObject1.bin").as_deref(), Some("/visio/embeddings/oleObject1.bin"));
    assert_eq!(resolve("/visio/pages/page1.xml", "/visio/embeddings/a.bin").as_deref(), Some("/visio/embeddings/a.bin"));
    assert_eq!(resolve("/visio/pages/page1.xml", "./x.bin").as_deref(), Some("/visio/pages/x.bin"));
    assert_eq!(resolve("/visio/pages/page1.xml", "../../../x.bin"), None);
}
