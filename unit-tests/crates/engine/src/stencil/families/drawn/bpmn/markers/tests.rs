use super::*;

/// Every glyph, with its name.
fn all() -> Vec<(&'static str, &'static Glyph)> {
    vec![
        ("envelope", &ENVELOPE),
        ("clock", &CLOCK),
        ("lined page", &LINED_PAGE),
        ("signal", &SIGNAL),
        ("multiple", &MULTIPLE),
        ("outlined plus", &OUTLINED_PLUS),
        ("error", &ERROR),
        ("escalation", &ESCALATION),
        ("cancel", &CANCEL),
        ("rewind", &REWIND),
        ("block arrow", &BLOCK_ARROW),
        ("disc", &DISC),
        ("gears", &GEARS),
        ("person", &PERSON),
        ("hand", &HAND_GLYPH),
        ("grid", &GRID),
        ("circled envelope", &CIRCLED_ENVELOPE),
        ("loop", &LOOP),
        ("upright bars", &BARS_UPRIGHT),
        ("lying bars", &BARS_LYING),
        ("wave", &WAVE),
        ("plus box", &PLUS_BOX),
        ("cross x", &CROSS_X),
        ("plus", &PLUS),
        ("asterisk", &ASTERISK),
        ("ring", &RING),
        ("double ring pentagon", &DOUBLE_RING_PENTAGON),
        ("ring pentagon", &RING_PENTAGON),
        ("ring plus", &RING_PLUS),
    ]
}

fn points_of(prim: &Prim) -> Vec<(f64, f64)> {
    match prim {
        Prim::Closed(p) | Prim::Open(p) => p.to_vec(),
        // A circle reaches its centre plus and minus its radius along each axis.
        Prim::Circle(cx, cy, r) => vec![(cx - r, cy - r), (cx + r, cy + r)],
    }
}

#[test]
fn every_glyphs_strokes_lie_inside_its_box() {
    for (name, glyph) in all() {
        for prim in glyph.hollow.iter().chain(glyph.dark) {
            for (u, v) in points_of(prim) {
                assert!((-1e-9..=1.0 + 1e-9).contains(&u) && (-1e-9..=1.0 + 1e-9).contains(&v), "{name}: ({u}, {v}) is outside the unit square");
            }
        }
    }
}

#[test]
fn a_dark_form_is_made_of_shapes_that_close_and_a_hollow_form_of_one_stroke_section() {
    let hide = Flag::Off;
    for (name, glyph) in all() {
        let hollow = sections(glyph, false, Place::Share, hide);
        assert_eq!(hollow.len(), 1, "{name}: one section of strokes");
        assert!(!hollow[0].fill, "{name}: a hollow marker takes no fill");
        let dark = sections(glyph, true, Place::Share, hide);
        assert_eq!(dark.is_empty(), glyph.dark.is_empty(), "{name}: a glyph with a dark form draws it");
        for path in dark.iter().filter(|p| p.fill) {
            let first = path.segs.first();
            let last = path.segs.last();
            let (Some(Seg::Move(x0, y0)), Some(end)) = (first, last) else { panic!("{name}: a filled path starts with a MoveTo") };
            let (x1, y1) = match end {
                Seg::Line(x, y) => (x, y),
                Seg::Half { to, .. } | Seg::Arc { to, .. } => (&to.0, &to.1),
                other => panic!("{name}: a filled path ends with a line or an arc, not {other:?}"),
            };
            assert!(
                (x0.value(1.0, 1.0) - x1.value(1.0, 1.0)).abs() < 1e-9 && (y0.value(1.0, 1.0) - y1.value(1.0, 1.0)).abs() < 1e-9,
                "{name}: it closes"
            );
            assert_eq!(path.segs.iter().filter(|s| matches!(s, Seg::Move(..))).count(), 1, "{name}: one run");
        }
    }
}

#[test]
fn a_fixed_place_puts_the_figure_in_a_square_of_inches() {
    let at = Place::Fixed { x: fw(0.5).plus(fk(-0.08)), y: fk(0.06), size: 0.16 };
    let segs = sections(&PLUS_BOX, false, at, Flag::Off);
    let first = segs[0].segs.first().expect("a first segment");
    let Seg::Move(x, y) = first else { panic!("a MoveTo first") };
    // At a box 3 inches wide, the unit square's lower left corner is 0.08 inch left of the middle, 0.06 inch up.
    assert!((x.value(3.0, 2.0) - 1.42).abs() < 1e-9 && (y.value(3.0, 2.0) - 0.06).abs() < 1e-9, "({}, {})", x.value(3.0, 2.0), y.value(3.0, 2.0));
    let far = segs[0].segs.iter().filter_map(|s| if let Seg::Line(x, _) = s { Some(x.value(3.0, 2.0)) } else { None }).fold(0.0_f64, f64::max);
    assert!((far - 1.58).abs() < 1e-9, "the square is 0.16 inch wide: {far}");
}
