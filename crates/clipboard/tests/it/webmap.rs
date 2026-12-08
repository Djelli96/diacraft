//! The browser's web custom format map: a map is written only for a slot its reader would take.

use diacraft_clipboard::webmap::{self, MAX_FORMATS, Platform};

#[test]
fn a_map_is_not_written_for_a_slot_the_read_would_refuse() {
    assert!(webmap::write("text/plain", MAX_FORMATS, Platform::Unix).is_empty());
    assert!(webmap::write("text/plain", MAX_FORMATS + 1, Platform::Windows).is_empty());
    let map = webmap::write("text/plain", 0, Platform::Unix);
    assert!(!map.is_empty(), "a slot below the limit is written");
    assert_eq!(webmap::find(&map, "text/plain"), Some(0));
}
