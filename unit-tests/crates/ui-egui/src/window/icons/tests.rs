use super::*;

/// Every base draws something, at the two sizes the ribbon uses, in both states, without a panic.
#[test]
fn every_icon_paints_shapes_in_both_states() {
    let ctx = egui::Context::default();
    let t = Tokens::light();
    let bases = [
        Base::Page,
        Base::Pages,
        Base::Bold,
        Base::Gear,
        Base::Cylinder,
        Base::Star,
        Base::Mark,
        Base::Undo,
        Base::Redo,
        Base::Octagon,
        Base::Printer,
        Base::PagePortrait,
        Base::PageLandscape,
    ];
    for base in bases {
        for size in [18.0, 32.0] {
            for enabled in [true, false] {
                let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let r = Rect::from_min_size(pos2(4.0, 4.0), egui::vec2(size, size));
                    paint(ui.painter(), r, Icon::of(base).with(Badge::Plus), &t, enabled);
                });
                out.textures_delta.clear();
                assert!(!out.shapes.is_empty(), "{base:?} at {size} painted nothing");
            }
        }
    }
}
