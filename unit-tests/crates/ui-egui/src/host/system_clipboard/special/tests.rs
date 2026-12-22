use super::*;

#[test]
fn every_format_has_its_own_word_and_is_found_by_it() {
    for format in PasteFormat::ALL {
        assert_eq!(PasteFormat::from_id(format.id()), Some(format));
        assert!(!format.name().is_empty() && format.result().ends_with('.'));
    }
    assert_eq!(PasteFormat::from_id("PNG"), None, "the words are lowercase");
    assert_eq!(PasteFormat::from_id(""), None);
    let mut ids: Vec<&str> = PasteFormat::ALL.iter().map(|f| f.id()).collect();
    ids.dedup();
    assert_eq!(ids.len(), PasteFormat::ALL.len());
}

#[test]
fn two_names_are_the_ones_the_census_saw() {
    assert_eq!(PasteFormat::Text.name(), "Unformatted Unicode Text");
    assert_eq!(PasteFormat::Bitmap.name(), "Bitmap");
}

#[test]
fn the_list_follows_the_kinds_of_a_plain_paste_in_order() {
    let kinds = [
        Kind::Svg,
        Kind::Emf,
        Kind::Wmf,
        Kind::Png,
        Kind::Dib,
        Kind::Bmp,
        Kind::Tiff,
        Kind::Jpeg,
        Kind::Gif,
        Kind::CfHtml,
        Kind::Html,
        Kind::Rtf,
        Kind::Text,
        Kind::DropFiles,
        Kind::UriList,
    ];
    // A scene is no kind of its own: the dialog's list reads a text to see whether it is one.
    let all: Vec<PasteFormat> = PasteFormat::ALL.into_iter().filter(|format| *format != PasteFormat::Excalidraw).collect();
    let mut seen: Vec<PasteFormat> = Vec::new();
    for kind in kinds {
        let format = PasteFormat::of(kind);
        if !seen.contains(&format) {
            seen.push(format);
        }
    }
    assert_eq!(seen, all[1..]);
}
