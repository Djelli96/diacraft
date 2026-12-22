use super::*;

#[test]
fn the_name_box_is_a_fifth_of_the_bar_between_90_and_180_points() {
    assert_eq!(name_width(640.0), 128.0);
    assert_eq!(name_width(200.0), 90.0);
    assert_eq!(name_width(1920.0), 180.0);
    assert_eq!(name_width(f32::NAN), 90.0);
}

#[test]
fn the_bar_keeps_the_room_for_its_text_at_the_narrowest_the_window_is_drawn() {
    // At 640 points: the margins, the name box, the two buttons, `fx` and the gaps leave the formula more than the least.
    let width = 640.0;
    let used = GAP + name_width(width) + GAP + BUTTON_W + 2.0 + BUTTON_W + GAP + GAP + BUTTON_W + GAP;
    assert!(width - used >= TEXT_MIN, "{}", width - used);
}
