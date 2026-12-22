use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn bundled_artwork_decodes_and_wrong_dimensions_or_truncation_are_refused() {
    let icon = window_icon().unwrap();
    assert_eq!(icon.rgba.len(), 256 * 256 * 4);
    assert_eq!(decode(COVER, COVER_WIDTH, COVER_HEIGHT).unwrap().len(), COVER_WIDTH * COVER_HEIGHT * 4);
    assert!(decode(COVER, 256, 256).is_err());
    assert!(decode(&ICON[..ICON.len() / 2], 256, 256).is_err());
    assert!(decode(&[], 256, 256).is_err());
}

/// The splash copy is a 256-colour picture that decodes to the pixels of its size, and it is the cover's halved, not another picture.
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_splash_copy_decodes_from_its_palette_and_only_at_its_own_size() {
    assert_eq!(decode(SPLASH, SPLASH_WIDTH, SPLASH_HEIGHT).unwrap().len(), SPLASH_WIDTH * SPLASH_HEIGHT * 4);
    assert!(decode(SPLASH, COVER_WIDTH, COVER_HEIGHT).is_err());
    assert!(decode(SPLASH, 256, 256).is_err());
    assert!(decode(&SPLASH[..SPLASH.len() / 2], SPLASH_WIDTH, SPLASH_HEIGHT).is_err());
    assert_eq!((SPLASH_WIDTH * 2, SPLASH_HEIGHT * 2), (COVER_WIDTH, COVER_HEIGHT - 1), "half the cover, the odd row dropped");
}
