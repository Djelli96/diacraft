use super::*;

#[test]
fn the_list_keys_select_within_the_list() {
    use ListKey::{Down, End, Home, Up};
    assert_eq!(moved(Some(0), 4, End), Some(3), "End selects the last row (observed)");
    assert_eq!(moved(Some(3), 4, Down), Some(3), "Down stays at the last row");
    assert_eq!(moved(Some(0), 4, Up), Some(0), "Up stays at the first");
    assert_eq!(moved(Some(2), 4, Up), Some(1));
    assert_eq!(moved(Some(1), 4, Down), Some(2));
    assert_eq!(moved(Some(2), 4, Home), Some(0));
    assert_eq!(moved(None, 4, Down), Some(0), "from no row, Down selects the first");
    assert_eq!(moved(None, 4, Up), Some(0), "and so does Up");
    assert_eq!(moved(Some(9), 4, Down), Some(3), "a place past the end comes back inside");
    assert_eq!(moved(Some(usize::MAX), 4, Down), Some(3));
    for key in [Up, Down, Home, End] {
        assert_eq!(moved(None, 0, key), None, "an empty list selects nothing");
        assert_eq!(moved(Some(0), 0, key), None);
    }
}

#[test]
fn ok_is_inactive_while_the_row_selected_is_the_page_shown() {
    assert!(can_take(Some(1), Some(2)));
    assert!(!can_take(Some(2), Some(2)), "observed");
    assert!(!can_take(None, Some(2)));
    assert!(can_take(Some(1), None));
}

#[test]
fn a_row_says_its_name_its_kind_and_whether_it_is_shown() {
    assert_eq!(spoken("Page-2", false, true), "Page-2, page, shown");
    assert_eq!(spoken("Page-1", false, false), "Page-1, page");
    assert_eq!(spoken("Background-1", true, true), "Background-1, background page, shown");
    assert_eq!(spoken("Background-1", true, false), "Background-1, background page");
}

#[test]
fn a_row_moved_out_of_sight_is_scrolled_into_it() {
    assert_eq!(in_sight(0.0, 2, 22.0, 220.0), 0.0, "in sight already");
    assert_eq!(in_sight(0.0, 12, 22.0, 220.0), 13.0 * 22.0 - 220.0, "below: its bottom at the list's bottom");
    assert_eq!(in_sight(200.0, 3, 22.0, 220.0), 66.0, "above: its top at the list's top");
    assert_eq!(in_sight(0.0, 0, 22.0, 10.0), 12.0, "a list shorter than a row shows the row's bottom");
}

#[test]
fn the_keys_are_the_lists_enter_and_esc_with_no_modifier() {
    let keys: Vec<Key> = KEYS.iter().map(|(k, _)| *k).collect();
    assert_eq!(keys, [Key::ArrowUp, Key::ArrowDown, Key::Home, Key::End, Key::Enter, Key::Escape]);
}
