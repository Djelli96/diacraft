use egui::{Color32, Pos2, Shape, pos2};

use super::*;

/// The shapes one diamond at `at` paints.
fn painted(at: Pos2) -> Vec<Shape> {
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        paint_diamond(ui.painter(), &Tokens::light(), at, Color32::RED, Color32::BLUE);
    });
    out.textures_delta.clear();
    out.shapes.into_iter().map(|clipped| clipped.shape).collect()
}

/// A diamond is a ring of the handle's white under a face of the colour given, edged with the ink given, centred on its place.
#[test]
fn a_diamond_is_the_ring_then_the_face_edged_with_the_ink() {
    let shapes = painted(pos2(50.0, 40.0));
    let paths: Vec<_> = shapes.iter().filter_map(|s| if let Shape::Path(p) = s { Some(p) } else { None }).collect();
    let [ring, face] = paths.as_slice() else { panic!("two polygons: {shapes:?}") };
    assert_eq!(ring.fill, Tokens::light().handle_fill);
    assert_eq!(face.fill, Color32::RED);
    assert_eq!(face.stroke.color, egui::epaint::ColorMode::Solid(Color32::BLUE));
    assert_eq!(face.points, [pos2(50.0, 33.5), pos2(56.5, 40.0), pos2(50.0, 46.5), pos2(43.5, 40.0)]);
}

/// A place that is not a number paints nothing.
#[test]
fn a_diamond_at_a_place_that_is_not_finite_paints_nothing() {
    for at in [pos2(f32::NAN, 0.0), pos2(0.0, f32::INFINITY)] {
        assert!(painted(at).iter().all(|s| !matches!(s, Shape::Path(_))), "{at:?}");
    }
}
