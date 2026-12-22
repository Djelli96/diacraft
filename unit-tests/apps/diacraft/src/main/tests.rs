use super::*;

#[test]
fn the_same_frame_decides_native_decorations_and_app_buttons() {
    for (frame, desktop) in [(craft_window::Frame::Desktop, true), (craft_window::Frame::App(Default::default()), false)] {
        let (viewport, _) = window_viewport(&frame);
        assert_eq!(viewport.decorations, Some(desktop));
        assert_eq!(viewport.title.as_deref(), Some("DiaCraft"));
        assert_eq!(viewport.app_id.as_deref(), Some(APP_ID));
        assert_eq!(window_buttons(&frame).is_none(), desktop);
    }
}
