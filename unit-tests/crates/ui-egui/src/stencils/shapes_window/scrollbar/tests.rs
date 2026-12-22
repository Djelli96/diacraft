use super::*;

fn shown(content: f32, offset: f32) -> Shown {
    Shown { area: Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 120.0)), content, offset, step: 24.0 }
}

#[test]
fn the_thumb_shows_the_share_in_view_and_where_it_is() {
    let (track, thumb) = shown(240.0, 0.0).parts();
    assert_eq!((track.top(), track.bottom()), (10.0, 110.0));
    assert!((thumb.height() - 50.0).abs() < 1.0e-4 && (thumb.top() - 10.0).abs() < 1.0e-4);
    let (_, end) = shown(240.0, 120.0).parts();
    assert!((end.bottom() - 110.0).abs() < 1.0e-4);
    // A very long list keeps a thumb that can be held.
    assert_eq!(shown(100_000.0, 0.0).parts().1.height(), MIN_THUMB);
}

#[test]
fn a_drag_of_the_thumb_goes_no_farther_than_the_ends() {
    let s = shown(240.0, 0.0);
    assert!((dragged_to(&s, 0.0, 25.0) - 60.0).abs() < 1.0e-4, "half the thumb's room is half the list");
    assert_eq!(dragged_to(&s, 0.0, 1_000.0), 120.0);
    assert_eq!(dragged_to(&s, 60.0, -1_000.0), 0.0);
}
