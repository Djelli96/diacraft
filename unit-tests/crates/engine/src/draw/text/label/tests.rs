use super::*;

#[test]
fn rerouting_selects_the_automatic_text_angle_edit() {
    use crate::draw::read::Pose;
    for (flip_x, flip_y) in [(false, false), (true, false), (false, true), (true, true)] {
        for angle in [0.0, 1.0] {
            let pose = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle, flip_x, flip_y };
            for ours in [false, true] {
                let routed = Routed { points: Vec::new(), pose, ours };
                for held in [-0.0, 0.0, 0.25] {
                    let edit = angle_edit(None, held, &routed, ours);
                    if (!ours && held != 0.0) || (angle == 0.0 && held == 0.0) {
                        assert!(edit.is_none());
                        continue;
                    }
                    let expected = if flip_x != flip_y { angle } else { -angle };
                    let value = match edit {
                        Some(CellEdit::Value(value)) if ours => value,
                        Some(CellEdit::Formula { formula, value: Some(value) }) if !ours => {
                            assert!(formula.is_parsed());
                            assert_eq!(formula.source.as_ref(), "IF(FlipX=FlipY,1,-1)*(0 deg-Angle)");
                            value
                        }
                        other => panic!("unexpected angle edit for {ours:?}, {pose:?}, {held}: {other:?}"),
                    };
                    assert_eq!(value.text().parse::<f64>().unwrap(), expected);
                }
            }
        }
    }
}

fn near(a: Option<P>, b: P) -> bool {
    a.is_some_and(|a| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9)
}

#[test]
fn native_midpoint_uses_half_of_the_unrounded_total_length() {
    let route = [(0.0, 0.0), (1.0, 0.0), (1.0, 4.0), (6.003, 4.0)];
    assert!(near(native_point(&route, 0.5, 0.0), (1.0015, 4.0)));
}

#[test]
fn a_displaced_pin_follows_the_normal_of_its_new_supporting_leg() {
    // Rounded measurements from the clean native gesture vectors, in inches.
    let source = (3.750, 6.100);
    let bend = |y| [source, (3.897638, source.1), (3.897638, y), (7.150, y)];
    let initial = bend(4.300);
    let (t, d) = project_pin(&initial, (4.885900, 4.602163)).unwrap();
    assert!((t - 0.564596).abs() < 1e-6 && (d - 0.302163).abs() < 1e-6);
    for (points, expected) in [
        (bend(5.000).to_vec(), (5.190683, 5.302163)),
        (vec![source, (7.150, 6.100)], (5.669627, 6.402163)),
        (bend(1.100).to_vec(), (4.199800, 1.505030)),
        (initial.to_vec(), (4.885900, 4.602163)),
    ] {
        let pin = native_point(&points, t, d).unwrap();
        assert!((pin.0 - expected.0).hypot(pin.1 - expected.1) < 3e-6, "{pin:?} {expected:?}");
    }
    let target = (7.150, 4.300);
    let (t, d) = project_pin(&[source, target], (5.807087, 5.487989)).unwrap();
    let pin = native_point(&[source, (target.0, 5.000)], t, d).unwrap();
    assert!((pin.0 - 5.739603).hypot(pin.1 - 5.899419) < 3e-6, "{pin:?}");
}

#[test]
fn the_middle_leg_of_an_odd_number_of_legs_is_the_one_in_the_middle() {
    // A Z: out 1, across 4, in 1.
    assert!(near(middle_of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 4.0), (2.0, 4.0)]), (1.0, 2.0)));
    // One straight leg: its middle.
    assert!(near(middle_of(&[(0.0, 0.0), (4.0, 0.0)]), (2.0, 0.0)));
}

#[test]
fn of_an_even_number_the_longer_of_the_two_in_the_middle_and_the_first_if_they_are_as_long() {
    // An L, 5 then 3: the first. 3 then 5: the second.
    assert!(near(middle_of(&[(0.0, 0.0), (5.0, 0.0), (5.0, 3.0)]), (2.5, 0.0)));
    assert!(near(middle_of(&[(0.0, 0.0), (3.0, 0.0), (3.0, 5.0)]), (3.0, 2.5)));
    assert!(near(middle_of(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)]), (2.0, 0.0)));
    // Four legs: the second and third are the middle two.
    assert!(near(middle_of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (6.0, 2.0), (6.0, 3.0)]), (3.5, 2.0)));
}

#[test]
fn a_route_of_no_length_or_no_points_has_its_point_or_none() {
    assert!(near(middle_of(&[(1.0, 1.0), (1.0, 1.0)]), (1.0, 1.0)));
    assert!(near(middle_of(&[(2.0, 3.0)]), (2.0, 3.0)));
    assert_eq!(middle_of(&[]), None);
}

#[test]
fn the_turn_that_makes_the_text_upright_is_the_negative_of_the_angle_and_its_positive_under_one_flip() {
    assert!((upright(0.5, false) + 0.5).abs() < 1e-12);
    assert!((upright(0.5, true) - 0.5).abs() < 1e-12);
    // Brought into range: minus three quarters of a turn is a quarter turn the other way.
    assert!((upright(-3.0 * std::f64::consts::FRAC_PI_2, false) + std::f64::consts::FRAC_PI_2).abs() < 1e-9);
}

fn anchor(t: f64, d: f64, offset: P) -> Anchored {
    Anchored { t, d, offset }
}

#[test]
fn an_anchor_is_a_share_along_the_way_and_a_distance_to_the_left_of_it_and_then_an_offset() {
    // A way east of four inches: half along, a tenth of an inch to the left, which is north on a page whose y runs up.
    let east = [(0.0, 0.0), (4.0, 0.0)];
    assert!(near(anchored_point(&east, &anchor(0.5, 0.1, (0.0, 0.0))), (2.0, 0.1)));
    // Drawn the other way the same share is the same place and the left of the way is south.
    let west = [(4.0, 0.0), (0.0, 0.0)];
    assert!(near(anchored_point(&west, &anchor(0.25, 0.1, (0.0, 0.0))), (3.0, -0.1)));
    // The offset is added on the page, whatever the way's direction.
    assert!(near(anchored_point(&east, &anchor(0.0, 0.0, (0.2, -0.05))), (0.2, -0.05)));
    // A bent way of two inches: three quarters along is half way up the second leg, and the left of a way going up is west.
    let bent = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
    assert!(near(anchored_point(&bent, &anchor(0.75, 0.1, (0.0, 0.0))), (0.9, 0.5)));
    // The corner belongs to the leg that ends there: the share a half of the bent way is the corner, seen from the first leg, going east.
    assert!(near(anchored_point(&bent, &anchor(0.5, 0.1, (0.0, 0.0))), (1.0, 0.1)));
}

#[test]
fn the_distance_along_is_a_whole_px_of_a_hundred_to_the_inch() {
    // 2.236 inches is 223.6 px, half of it 111.8 px, which draw.io rounds to 112 px: 1.12 inches, and not 1.118.
    let way = [(0.0, 0.0), (2.236, 0.0)];
    assert!(near(anchored_point(&way, &anchor(0.5, 0.0, (0.0, 0.0))), (1.12, 0.0)));
}

#[test]
fn a_share_out_of_range_or_no_number_and_a_way_that_is_nothing_are_read_as_they_are_elsewhere() {
    let way = [(0.0, 0.0), (4.0, 0.0)];
    assert!(near(anchored_point(&way, &anchor(-3.0, 0.0, (0.0, 0.0))), (0.0, 0.0)), "before the start is the start");
    assert!(near(anchored_point(&way, &anchor(9.0, 0.0, (0.0, 0.0))), (4.0, 0.0)), "past the end is the end");
    assert!(
        near(anchored_point(&way, &anchor(f64::NAN, f64::INFINITY, (f64::NAN, 0.0))), (2.0, 0.0)),
        "no number is the middle, no distance, no offset"
    );
    assert_eq!(anchored_point(&[], &anchor(0.5, 0.0, (0.0, 0.0))), None);
    assert!(
        near(anchored_point(&[(1.0, 2.0)], &anchor(0.5, 0.3, (0.1, 0.1))), (1.1, 2.1)),
        "one point is a way of no length: the point, then the offset"
    );
    assert!(near(anchored_point(&[(1.0, 2.0), (1.0, 2.0)], &anchor(0.5, 0.3, (0.0, 0.0))), (1.0, 2.0)), "and two that are one");
    // A leg of no length in front of the way is passed over, and the way's direction is the first leg that has one.
    let jog = [(0.0, 0.0), (0.0, 0.0), (0.0, 2.0)];
    assert!(near(anchored_point(&jog, &anchor(0.5, 0.1, (0.0, 0.0))), (-0.1, 1.0)));
}

#[test]
fn a_background_of_0_255_or_nothing_paints_nothing_and_any_colour_is_kept() {
    for none in [None, Some(""), Some("0"), Some("255"), Some(" 0 ")] {
        assert!(paints_nothing(none), "{none:?}");
    }
    for colour in [Some("#FFFFFF"), Some("#000000"), Some("2"), Some("1")] {
        assert!(!paints_nothing(colour), "{colour:?}");
    }
}
