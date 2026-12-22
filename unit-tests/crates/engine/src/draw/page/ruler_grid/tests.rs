use super::*;

#[test]
fn a_density_reads_as_the_grid_and_the_ruler_draw_it() {
    for (d, k) in [
        (0.0, GridKind::Fixed),
        (0.4, GridKind::Fixed),
        (-0.4, GridKind::Fixed),
        (2.0, GridKind::Coarse),
        (4.0, GridKind::Normal),
        (8.0, GridKind::Fine),
    ] {
        assert_eq!(GridKind::of_density(d), k, "{d}");
    }
    for d in [10.0, 1.0, 3.0, -2.0, 1.0e300, f64::NAN, f64::INFINITY] {
        assert_eq!(GridKind::of_density(d), GridKind::Normal, "{d}");
    }
    for (d, k) in [
        (32.0, Subdivisions::Fine),
        (16.0, Subdivisions::Normal),
        (8.0, Subdivisions::Coarse),
        (20.0, Subdivisions::Normal),
        (0.0, Subdivisions::Normal),
    ] {
        assert_eq!(Subdivisions::of_density(d), k, "{d}");
    }
    assert_eq!(Subdivisions::of_density(f64::NAN), Subdivisions::Normal);
    for k in GridKind::ALL {
        assert_eq!(GridKind::of_density(k.density()), k);
        assert_eq!(GridKind::from_word(k.word()), Some(k));
        assert_eq!(GridKind::from_word(&k.caption().to_uppercase()), Some(k));
    }
    for k in Subdivisions::ALL {
        assert_eq!(Subdivisions::of_density(k.density()), k);
        assert_eq!(Subdivisions::from_word(k.word()), Some(k));
    }
    assert_eq!(Subdivisions::from_word("fixed"), None);
    assert_eq!(GridKind::from_word("medium"), None);
}

#[test]
fn a_length_is_refused_only_out_of_its_range() {
    use LengthField::{GridOrigin, MinSpacing, RulerZero};
    assert_eq!(length_refusal(MinSpacing, 0.0, false), None);
    assert_eq!(length_refusal(MinSpacing, 0.0, true), Some("must be more than 0 for a fixed grid"));
    assert_eq!(length_refusal(MinSpacing, -0.1, false), Some("must be 0 or more"));
    assert_eq!(length_refusal(MinSpacing, 0.5, true), None);
    assert_eq!(length_refusal(GridOrigin, -600.0, false), None, "negative origins occur");
    assert_eq!(length_refusal(RulerZero, MAX_COORD, false), None);
    assert_eq!(length_refusal(RulerZero, -MAX_COORD * 2.0, false), Some("is too large"));
    assert_eq!(length_refusal(GridOrigin, f64::NAN, false), Some("must be a number"));
}
