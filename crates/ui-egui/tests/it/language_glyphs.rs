//! The characters of the built-in catalogs against the faces the window writes its labels with.

use std::collections::BTreeSet;
use std::path::Path;

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::fonts::strong_family;
use egui::{FontFamily, FontId};

use crate::support::{Rest, window};

/// A character of a translation that no face of the window has is drawn as a box, so every character of every built-in catalog has a glyph in the faces the
/// window writes its labels with.
#[test]
fn every_character_of_a_built_in_catalog_has_a_glyph_in_the_windows_faces() {
    let mut w = window(DiacraftApp::new(Session::new(), None), [640.0, 480.0]);
    w.rest();
    let locales = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../i18n/app/locales");
    let mut missing: BTreeSet<(String, char)> = BTreeSet::new();
    for info in diacraft_i18n::offered().iter().filter(|info| info.code != diacraft_i18n::ENGLISH_CODE) {
        let catalog = std::fs::read_to_string(locales.join(info.code).join("diacraft.tsv")).unwrap();
        let translations = catalog.lines().filter(|line| !line.starts_with('#')).filter_map(|line| line.split('\t').nth(2));
        for c in translations.flat_map(str::chars).filter(|c| !c.is_whitespace()) {
            let drawn = [FontFamily::Proportional, strong_family()]
                .into_iter()
                .all(|family| w.ctx.fonts_mut(|fonts| fonts.has_glyph(&FontId::new(12.0, family), c)));
            if !drawn {
                missing.insert((info.code.to_owned(), c));
            }
        }
    }
    assert!(missing.is_empty(), "characters of the catalogs that the window's faces lack: {missing:?}");
}
