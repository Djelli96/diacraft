use diacraft_render::GradientStop;

use super::*;

fn grey(v: u8) -> Rgba {
    Rgba { r: v, g: v, b: v, a: 255 }
}

#[test]
fn black_to_white_is_64_bands_coloured_at_their_middles() {
    let s = vec![(0.0, grey(0)), (1.0, grey(255))];
    let b = bands(&s);
    assert_eq!(b.len(), 64);
    assert_eq!(b[0].color, grey(2));
    assert_eq!(b[1].color, grey(6));
    assert_eq!(b[63].color, grey(253));
    assert_eq!((b[0].t0, b[63].t1), (0.0, 1.0));
}

#[test]
fn a_small_change_is_few_bands_and_many_stops_share_256() {
    assert_eq!(bands_between(grey(10), grey(13)), 2);
    assert_eq!(bands_between(grey(10), grey(10)), 1);
    let many: Vec<(f64, Rgba)> = (0..=10).map(|i| (f64::from(i) / 10.0, grey(if i % 2 == 0 { 0 } else { 255 }))).collect();
    // Ten intervals of 64 ask for 640: each becomes floor(64 × 256 / 640) = 25.
    assert_eq!(bands(&many).len(), 250);
}

#[test]
fn stops_are_clamped_and_never_fall_back() {
    let g = Gradient {
        kind: GradientKind::Linear { start: Point::ZERO, end: Point::new(1.0, 0.0) },
        stops: vec![
            GradientStop { offset: 0.5, color: grey(1) },
            GradientStop { offset: 0.2, color: grey(2) },
            GradientStop { offset: f64::NAN, color: grey(3) },
            GradientStop { offset: 7.0, color: grey(4) },
        ],
    };
    let s: Vec<f64> = stops(&g).iter().map(|s| s.0).collect();
    assert_eq!(s, vec![0.5, 0.5, 0.5, 1.0]);
}
