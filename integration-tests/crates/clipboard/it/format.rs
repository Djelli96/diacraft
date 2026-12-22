//! The names a format goes under.

use diacraft_clipboard::{CustomFormat, Format, MAX_NAME_BYTES, NameError, WindowsData};

fn shapes() -> CustomFormat {
    CustomFormat::new("DiaCraft Shapes", "app.diacraft.shapes", "application/x-diacraft-shapes").unwrap()
}

#[test]
fn a_format_goes_under_each_systems_name() {
    let own = Format::Custom(shapes());
    assert_eq!(own.windows_name(), Some("DiaCraft Shapes"));
    assert_eq!(own.mac_name(), "app.diacraft.shapes");
    assert_eq!(own.mime_names(), ["application/x-diacraft-shapes"]);
    assert_eq!((Format::Png.windows_name(), Format::Png.mac_name(), Format::Png.mime_names()), (Some("PNG"), "public.png", vec!["image/png"]));
    // Text has a number of its own on Windows, and five names on X11 and Wayland, the best first.
    assert_eq!(Format::Text.windows_name(), None);
    assert_eq!(Format::Text.mac_name(), "public.utf8-plain-text");
    assert_eq!(Format::Text.mime_names(), ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain", "TEXT", "STRING"]);
}

#[test]
fn a_name_the_systems_cannot_hold_is_refused() {
    let of = |w: &str, m: &str, mime: &str| CustomFormat::new(w, m, mime).map(drop);
    let long = "a".repeat(MAX_NAME_BYTES + 1);
    let longest = format!("a/{}", "b".repeat(MAX_NAME_BYTES - 2));
    assert_eq!(of("Mine", "a.b", &longest), Ok(()));
    assert_eq!(of("", "a.b", "a/b"), Err(NameError::Empty));
    assert_eq!(of("Mine", "", "a/b"), Err(NameError::Empty));
    assert_eq!(of("Mine", "a.b", ""), Err(NameError::Empty));
    assert_eq!(of(&long, "a.b", "a/b"), Err(NameError::TooLong));
    assert_eq!(of("Mine", &long, "a/b"), Err(NameError::TooLong));
    assert_eq!(of("Mine", "a.b", &format!("a/{long}")), Err(NameError::TooLong));
    assert_eq!(of("A\u{0}B", "a.b", "a/b"), Err(NameError::Character('\u{0}')));
    assert_eq!(of("Schön", "a.b", "a/b"), Err(NameError::Character('ö')));
    assert_eq!(of(" Mine", "a.b", "a/b"), Err(NameError::Character(' ')));
    assert_eq!(of("Mine", "a b", "a/b"), Err(NameError::Character(' ')));
    assert_eq!(of("Mine", "a.b", "a b/c"), Err(NameError::Character(' ')));
    for mime in ["shapes", "a/", "/b", "a/b/c"] {
        assert_eq!(of("Mine", "a.b", mime), Err(NameError::NotMime), "{mime}");
    }
}

#[test]
fn a_name_of_a_common_or_a_protocol_format_is_refused() {
    let of = |w: &str, m: &str, mime: &str| CustomFormat::new(w, m, mime).map(drop);
    for (w, m, mime) in [
        ("png", "a.b", "a/b"),
        ("Mine", "public.png", "a/b"),
        ("Mine", "public.utf8-plain-text", "a/b"),
        ("Mine", "a.b", "image/png"),
        ("Mine", "a.b", "text/plain"),
        ("Mine", "a.b", "text/plain;charset=utf-8"),
        ("TARGETS", "a.b", "a/b"),
        ("Mine", "MULTIPLE", "a/b"),
    ] {
        assert_eq!(of(w, m, mime), Err(NameError::Reserved), "{w} {m} {mime}");
    }
}

/// `CF_DIBV5` is a standard Windows format with a number of its own, not a registered name, and no other system has it.
#[test]
fn the_windows_bitmap_is_the_standard_format_17_and_has_no_name() {
    assert_eq!(Format::DibV5.windows_standard(), Some(17));
    assert_eq!(Format::Text.windows_standard(), Some(13));
    assert_eq!((Format::Png.windows_standard(), Format::Custom(shapes()).windows_standard()), (None, None));
    assert_eq!(Format::DibV5.windows_name(), None, "never registered under a string");
    assert!(Format::DibV5.mime_names().is_empty(), "no X11 or Wayland type");
}

/// `CF_DIB` (8) and `CF_HDROP` (15) are standard Windows formats read by their numbers; a list of files goes by each system's own name for it.
#[test]
fn a_list_of_files_goes_by_each_systems_name_and_the_older_bitmap_has_its_number() {
    assert_eq!((Format::Dib.windows_standard(), Format::FileList.windows_standard()), (Some(8), Some(15)));
    assert_eq!((Format::Dib.windows_name(), Format::FileList.windows_name()), (None, None), "never registered under a string");
    assert!(Format::Dib.mime_names().is_empty() && Format::Dib.mac_name().is_empty(), "Windows alone has it");
    assert_eq!(Format::FileList.mime_names(), ["text/uri-list"]);
    assert_eq!(Format::FileList.mac_name(), "public.file-url");
    for (windows, mac, mime) in [("Mine", "public.file-url", "a/b"), ("Mine", "a.b", "text/uri-list")] {
        assert_eq!(CustomFormat::new(windows, mac, mime).map(drop), Err(NameError::Reserved), "{mac} {mime}");
    }
}

/// `CF_ENHMETAFILE` is a standard Windows format with a number of its own, held as a handle to a metafile the system makes from the bytes: the Windows client
/// puts it through the call that makes that handle, never through the call that copies bytes into a block of memory. No other system has it.
#[test]
fn the_enhanced_metafile_is_the_standard_format_14_put_as_a_handle_v12() {
    assert_eq!(Format::Emf.windows_standard(), Some(14));
    assert_eq!(Format::Emf.windows_name(), None, "never registered under a string");
    assert!(Format::Emf.mime_names().is_empty() && Format::Emf.mac_name().is_empty(), "Windows alone has it");
    assert_eq!(Format::Emf.windows_data(), WindowsData::EnhancedMetafile);
    assert_eq!(Format::Text.windows_data(), WindowsData::Text);
    for format in [Format::Png, Format::DibV5, Format::Dib, Format::FileList, Format::Custom(shapes())] {
        assert_eq!(format.windows_data(), WindowsData::Memory, "{format:?}");
    }
}
