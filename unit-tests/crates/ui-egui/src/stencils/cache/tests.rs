use super::*;

type Small = Kept<u32, 8, 100>;

fn keys(k: &Small) -> Vec<String> {
    let mut keys: Vec<String> = k.held.keys().cloned().collect();
    keys.sort();
    keys
}

#[test]
fn it_holds_at_most_its_entries_and_gives_up_the_ones_looked_at_longest_ago() {
    let mut k = Small::default();
    for i in 0..8 {
        k.insert(format!("k{i}"), i, 1);
    }
    assert_eq!(k.len(), 8);
    // The first is looked at, so it is no longer the oldest.
    assert_eq!(k.get("k0"), Some(&0));
    k.insert("k8".to_owned(), 8, 1);
    assert!(k.len() <= 8, "{}", k.len());
    assert_eq!(keys(&k), ["k0", "k4", "k5", "k6", "k7", "k8"], "the three oldest went, and room is left for more");
    assert_eq!(k.bytes(), 6);
}

#[test]
fn it_holds_at_most_its_bytes() {
    let mut k = Small::default();
    k.insert("a".to_owned(), 1, 40);
    k.insert("b".to_owned(), 2, 40);
    k.insert("c".to_owned(), 3, 40);
    assert!(k.bytes() <= 100, "{}", k.bytes());
    assert_eq!(keys(&k), ["b", "c"]);
    k.insert("d".to_owned(), 4, 101);
    assert!(!k.contains_key("d"), "a value past the cap by itself is not kept");
    k.insert("e".to_owned(), 5, 100);
    assert_eq!((keys(&k), k.bytes()), (vec!["e".to_owned()], 100));
}

#[test]
fn a_view_of_the_largest_figures_and_icons_is_held_whole() {
    // More tiles than a view holds: a pane at its widest and a screen at its tallest come to about a hundred.
    const VIEW: usize = 120;
    let figure = super::super::MAX_TILE_POINTS * (size_of::<crate::edit::geom::P>() + size_of::<[usize; 3]>());
    let icon = crate::icon_image::MAX_SIDE * crate::icon_image::MAX_SIDE * 4;
    // Giving up leaves three quarters of a cap.
    assert!(VIEW * figure <= MAX_FIGURE_BYTES / 4 * 3, "{figure}");
    assert!(VIEW * icon <= MAX_ICON_PIXEL_BYTES / 4 * 3, "{icon}");
    const { assert!(VIEW < MAX_FIGURES / 4 * 3 && VIEW < MAX_ICONS / 4 * 3) };
}

#[test]
fn a_key_put_again_replaces_its_value_and_its_bytes() {
    let mut k = Small::default();
    k.insert("a".to_owned(), 1, 60);
    k.insert("a".to_owned(), 2, 30);
    assert_eq!((k.len(), k.bytes(), k.peek("a")), (1, 30, Some(&2)));
}

#[test]
fn what_is_retained_and_cleared_gives_back_its_bytes() {
    let mut k = Small::default();
    k.insert("file-1\u{1}2".to_owned(), 1, 10);
    k.insert("rectangle".to_owned(), 2, 20);
    k.retain(|key| !key.contains('\u{1}'));
    assert_eq!((k.len(), k.bytes()), (1, 20));
    k.clear();
    assert_eq!((k.len(), k.bytes(), k.is_empty()), (0, 0, true));
}

#[test]
fn the_order_of_a_long_run_keeps_the_latest_and_never_passes_a_cap() {
    let mut k = Small::default();
    for i in 0..1_000_u32 {
        k.insert(format!("k{i}"), i, 1 + (i as usize) % 30);
        assert!(k.len() <= 8 && k.bytes() <= 100, "{i}: {} {}", k.len(), k.bytes());
        assert_eq!(k.peek(&format!("k{i}")), Some(&i), "the one put last is held");
    }
    assert_eq!(k.bytes(), k.held.values().map(|s| s.bytes).sum::<usize>());
}
