use super::*;

/// **No character of a set is a box**: the grid is set in the monospace family, and each character is laid out there under the policy that panics for a character no face has (the
/// default draws a box, which a test would not see).
#[test]
fn every_character_of_every_set_is_drawn_by_the_bundled_monospace_faces() {
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::fonts::font_definitions());
    ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Panic);
    let mut missing = String::new();
    let mut out = ctx.run_pass(egui::RawInput::default(), |ctx| {
        for (_, chars) in SETS {
            for c in chars.chars() {
                let id = egui::FontId::monospace(14.0);
                let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    ctx.fonts_mut(|f| f.layout_no_wrap(c.to_string(), id, Default::default()));
                }));
                if drawn.is_err() {
                    missing.push(c);
                }
            }
        }
    });
    // The pass made textures for the glyphs it laid out; they have no window to go to.
    out.textures_delta.clear();
    assert_eq!(missing, "", "characters of the sets that the bundled faces cannot draw");
}

/// Every set holds characters, no set repeats one, and no character is a control or a format mark: a symbol is something a person can see.
#[test]
fn the_sets_hold_visible_characters_once_each() {
    for (name, chars) in SETS {
        assert!(!chars.is_empty(), "{name}");
        let mut seen: Vec<char> = chars.chars().collect();
        let n = seen.len();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), n, "{name}: a character twice");
        assert!(chars.chars().all(|c| !c.is_control() && !c.is_whitespace()), "{name}");
    }
}
