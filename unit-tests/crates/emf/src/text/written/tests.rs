use super::*;

fn corners(w: &Written) -> Vec<Vec<(f64, f64)>> {
    w.bands().iter().map(|b| b.iter().map(|p| (p.x, p.y)).collect()).collect()
}

/// The numbers of the four letters of the text vectors: reference point (360, 360), em 240, places 0, 144, 259 and 360
/// and the end 533 twips.
#[test]
fn a_band_reaches_half_an_em_past_the_ends_and_an_em_across() {
    let w = Written::sample(240, 0, &[([360, 360], &[144, 115, 101, 173])]);
    assert_eq!(corners(&w), vec![vec![(240.0, 120.0), (1013.0, 120.0), (1013.0, 600.0), (240.0, 600.0)]]);
}

/// A quarter turn counterclockwise: the baseline runs up the page, so the band does too ((c)).
#[test]
fn a_turned_run_s_band_turns_with_it() {
    let w = Written::sample(240, 900, &[([1440, 2160], &[144, 115, 101, 173])]);
    let got = corners(&w);
    let want = [(1200.0, 2280.0), (1200.0, 1507.0), (1680.0, 1507.0), (1680.0, 2280.0)];
    assert!(got[0].iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < 1.0e-6 && (g.1 - w.1).abs() < 1.0e-6), "{got:?}");
}

/// A glyph whose place lies before the reference point stretches the band to that place; each piece has its own band.
#[test]
fn a_band_reaches_a_glyph_placed_before_the_point_and_each_piece_has_one() {
    // Places 0 and -100, the end -50: the lowest place is -100, and the end and the point lie at -50 and 0.
    let w = Written::sample(240, 0, &[([1000, 1000], &[-100, 50]), ([2000, 1000], &[100])]);
    assert_eq!(
        corners(&w),
        vec![
            vec![(780.0, 760.0), (1120.0, 760.0), (1120.0, 1240.0), (780.0, 1240.0)],
            vec![(1880.0, 760.0), (2220.0, 760.0), (2220.0, 1240.0), (1880.0, 1240.0)],
        ]
    );
}

/// A run in units of two twips has the bands of the same run in twips, the units taken back to twips.
#[test]
fn a_band_of_a_run_in_units_is_in_twips() {
    let twips = Written::sample(240, 0, &[([360, 360], &[144, 116, 100, 172])]);
    let units = Written::sample_in(2, 120, 0, &[([180, 180], &[72, 58, 50, 86])]);
    assert_eq!(corners(&units), corners(&twips));
    assert_eq!(corners(&units), vec![vec![(240.0, 120.0), (1012.0, 120.0), (1012.0, 600.0), (240.0, 600.0)]]);
}
