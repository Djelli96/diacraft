
#[test]
fn a_place_is_inside_a_square_and_outside_past_its_edge() {
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    assert!(inside(&square, (1.0, 1.0)));
    assert!(!inside(&square, (3.0, 1.0)));
    assert!(!inside(&square, (1.0, -0.1)));
    let turned = [(0.0, 0.0), (0.0, 2.0), (2.0, 2.0), (2.0, 0.0)];
    assert!(inside(&turned, (1.0, 1.0)), "either turn");
}
    &ARMS
}

/// The bytes the backbones' hook data takes in the program.
