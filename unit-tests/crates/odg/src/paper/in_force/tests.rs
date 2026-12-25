use super::*;

#[test]
fn a_length_is_changed_while_a_scale_is_in_force_and_no_longer() {
    let lengths = || (of_paper(1.0), on_paper_read(1.0), on_paper(1.0));
    assert_eq!(lengths(), (1.0, 1.0, 1.0));
    {
        let _outer = InForce::new(Scale::of(1.0, 50.0), Scale::of(1.0, 10.0));
        assert_eq!(lengths(), (50.0, 0.02, 0.1));
        {
            let _inner = InForce::new(None, None);
            assert_eq!(lengths(), (1.0, 1.0, 1.0));
        }
        assert_eq!(lengths(), (50.0, 0.02, 0.1));
    }
    assert_eq!(lengths(), (1.0, 1.0, 1.0));
}

/// A step is no longer than a hundredth of a millimetre on either paper, and no longer than one of the drawing.
#[test]
fn a_drawing_larger_on_paper_than_it_is_has_as_many_steps_in_a_hundredth() {
    let steps = |read: (f64, f64), made: (f64, f64)| {
        let _scales = InForce::new(Scale::of(read.0, read.1), Scale::of(made.0, made.1));
        steps_in_a_hundredth()
    };
    for (scale, want) in
        [((1.0, 1.0), 1), ((1.0, 100.0), 1), ((2.0, 1.0), 2), ((3.0, 1.0), 3), ((20.0, 1.0), 20), ((125.0, 3.0), 42), ((49.0, 1.0), 49)]
    {
        assert_eq!(steps(scale, scale), want, "{scale:?}");
        assert_eq!((steps(scale, (1.0, 1.0)), steps((1.0, 100.0), scale)), (want, want), "{scale:?} for one of the two files");
    }
    assert_eq!(steps((2.0e9, 1.0), (1.0, 1.0)), 1_000_000, "the most");
}
