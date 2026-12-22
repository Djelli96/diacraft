use super::*;

#[test]
fn the_targets_of_the_colors_dialog_name_the_nine_slots_in_order() {
    for (at, slot) in SLOTS.iter().enumerate() {
        let target = format!("theme_{}", slot.word);
        assert_eq!(slot_of_target(&target).map(|(i, _)| i), Some(at), "{target}");
    }
    assert_eq!(slot_of_target("accent1"), None);
    assert_eq!(slot_of_target("theme_accent7"), None);
}

#[test]
fn the_places_of_dark_light_and_background_are_theirs() {
    assert_eq!((SLOTS[DARK].word, SLOTS[LIGHT].word, SLOTS[BACKGROUND].word), ("dark", "light", "background"));
}
