use super::*;

#[test]
fn a_word_names_a_slot_in_either_spelling() {
    assert_eq!(ThemeSlot::parse("accent2"), Some(ThemeSlot::Accent(2)));
    assert_eq!(ThemeSlot::parse("AccentColor2"), Some(ThemeSlot::Accent(2)));
    assert_eq!(ThemeSlot::parse("AccentColor"), Some(ThemeSlot::Accent(1)));
    assert_eq!(ThemeSlot::parse(" BACKGROUND "), Some(ThemeSlot::Background));
    assert_eq!(ThemeSlot::parse("variant7"), Some(ThemeSlot::Variant(7)));
    assert_eq!(ThemeSlot::parse("VariantColor3"), Some(ThemeSlot::Variant(3)));
    for no in ["accent0", "accent7", "variant8", "variant0", "accent", "", "accent-1", "accent 2", "accent2x"] {
        assert_eq!(ThemeSlot::parse(no), None, "{no:?}");
    }
}

#[test]
fn every_slot_round_trips_through_its_id_and_its_themeval_name() {
    let all = COLUMNS.iter().copied().chain((1..=7).map(ThemeSlot::Variant));
    for slot in all {
        assert_eq!(ThemeSlot::parse(&slot.id()), Some(slot));
        assert_eq!(ThemeSlot::parse(&slot.themeval_name()), Some(slot));
    }
}

#[test]
fn a_pick_is_written_as_a_theme_guarded_call_of_themeval_with_the_tint_of_its_row() {
    let pick = |slot, tint| ThemePick { slot, tint };
    assert_eq!(pick(ThemeSlot::Accent(2), 0).formula(), r#"THEMEGUARD(THEMEVAL("AccentColor2"))"#);
    assert_eq!(pick(ThemeSlot::Accent(1), 0).formula(), r#"THEMEGUARD(THEMEVAL("AccentColor"))"#);
    assert_eq!(pick(ThemeSlot::Accent(2), 40).formula(), r#"THEMEGUARD(MSOTINT(THEMEVAL("AccentColor2"),40))"#);
    assert_eq!(pick(ThemeSlot::Accent(6), -25).formula(), r#"THEMEGUARD(MSOTINT(THEMEVAL("AccentColor6"),-25))"#);
    assert_eq!(pick(ThemeSlot::Variant(3), 0).formula(), r#"THEMEGUARD(THEMEVAL("VariantColor3"))"#);
    assert_eq!(pick(ThemeSlot::Background, 0).formula(), r#"THEMEGUARD(THEMEVAL("BackgroundColor"))"#);
}

#[test]
fn a_pick_parses_from_its_word_and_the_word_round_trips() {
    for text in ["accent2", "accent2:40", "dark:-5", "light:-100", "variant4:100", "background"] {
        let pick = ThemePick::parse(text).unwrap();
        assert_eq!(pick.word(), format!("{PICK_PREFIX}{text}"));
    }
    let refusals = ["accent9", "accent2:101", "accent2:-101", "accent2:x", "accent2:", "accent2:40:3", "nope", ""];
    for text in refusals {
        assert!(ThemePick::parse(text).is_err(), "{text:?}");
    }
    let words = ThemePick::parse("accent2:200").unwrap_err();
    assert!(words.contains("-100") && words.contains("100"), "{words}");
}

#[test]
fn a_swatch_is_named_by_colour_slot_and_shade() {
    let pick = ThemePick { slot: ThemeSlot::Accent(6), tint: -25 };
    assert_eq!(pick.label(), "Accent 6, Darker 25%");
    assert_eq!(ThemePick { slot: ThemeSlot::Accent(6), tint: 60 }.label(), "Accent 6, Lighter 60%");
    assert_eq!(ThemePick { slot: ThemeSlot::Dark, tint: 0 }.label(), "Dark");
    let swatch = Swatch { pick, colour: Some(Rgb(0x1A, 0xA3, 0xB0)) };
    assert_eq!(swatch.tooltip(), "Turquoise, Accent 6, Darker 25%");
    assert_eq!(Swatch { pick, colour: None }.tooltip(), "Accent 6, Darker 25%");
}

#[test]
fn colours_are_named_by_hue_and_greys_by_lightness() {
    assert_eq!(colour_name(Rgb(0, 0, 0)), "Black");
    assert_eq!(colour_name(Rgb(255, 255, 255)), "White");
    assert_eq!(colour_name(Rgb(128, 128, 128)), "Grey");
    assert_eq!(colour_name(Rgb(255, 0, 0)), "Red");
    assert_eq!(colour_name(Rgb(0, 160, 0)), "Green");
    assert_eq!(colour_name(Rgb(0, 0, 255)), "Blue");
    assert_eq!(colour_name(Rgb(255, 235, 235)), "Light red");
    assert_eq!(colour_name(Rgb(40, 0, 0)), "Dark red");
}

#[test]
fn the_columns_are_light_dark_light_dark_and_the_six_accents_and_the_shade_ladders_are_those_of_the_sample_files() {
    // Ten columns, the first four white, black, white and black in every theme, the last six Accent 1 to 6.
    let want = [
        ThemeSlot::Light,
        ThemeSlot::Dark,
        ThemeSlot::Light,
        ThemeSlot::Dark,
        ThemeSlot::Accent(1),
        ThemeSlot::Accent(2),
        ThemeSlot::Accent(3),
        ThemeSlot::Accent(4),
        ThemeSlot::Accent(5),
        ThemeSlot::Accent(6),
    ];
    assert_eq!(COLUMNS, want);
    assert_eq!(shades(ThemeSlot::Light), [-5, -15, -25, -35, -50]);
    assert_eq!(shades(ThemeSlot::Dark), [50, 35, 25, 15, 5]);
    for n in 1..=6 {
        assert_eq!(shades(ThemeSlot::Accent(n)), [80, 60, 40, -25, -50]);
    }
    // Background is still a colour a command can name, though no column shows it.
    assert_eq!(ThemeSlot::parse("background"), Some(ThemeSlot::Background));
    assert!(!COLUMNS.contains(&ThemeSlot::Background));
}

#[test]
fn a_palette_has_ten_columns_that_know_their_place_and_a_repeated_colour_is_worked_out_once() {
    let doc = Document::new_blank();
    let palette = colours(&doc, 1).unwrap();
    assert_eq!(palette.columns.iter().map(|c| c.column).collect::<Vec<_>>(), (1..=10).collect::<Vec<_>>());
    assert!(palette.columns.iter().all(|c| c.swatches.len() == 6));
    assert_eq!(palette.columns[2].swatches, palette.columns[0].swatches);
    assert_eq!(palette.columns[3].swatches, palette.columns[1].swatches);
    assert_eq!(palette.variants.len(), 7);
}

#[test]
fn the_shade_rows_are_five_and_the_standard_colours_ten() {
    for slot in COLUMNS {
        assert_eq!(shades(slot).len(), 5);
    }
    assert_eq!(STANDARD_COLOURS.len(), 10);
    let mut seen: Vec<Rgb> = STANDARD_COLOURS.iter().map(|(_, c)| *c).collect();
    seen.sort_by_key(|c| (c.0, c.1, c.2));
    seen.dedup();
    assert_eq!(seen.len(), 10, "ten different colours");
}
