use super::*;

fn close(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> bool {
    a.iter().flatten().zip(b.iter().flatten()).all(|(x, y)| (x - y).abs() < 1.0e-9)
}

/// The turn `craft-effects` makes of three angles, in its own space (y down): about x, then y, then z.
fn as_the_crate_turns(angles: [f64; 3]) -> [[f64; 3]; 3] {
    let [(sa, ca), (sb, cb), (sc, cc)] = angles.map(|d| d.to_radians().sin_cos());
    let x = [[1.0, 0.0, 0.0], [0.0, ca, -sa], [0.0, sa, ca]];
    let y = [[cb, 0.0, sb], [0.0, 1.0, 0.0], [-sb, 0.0, cb]];
    let z = [[cc, -sc, 0.0], [sc, cc, 0.0], [0.0, 0.0, 1.0]];
    product(&z, &product(&y, &x))
}

fn flipped(turn: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let sign = [1.0, -1.0, 1.0];
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| sign[i] * sign[j] * turn[i][j]))
}

#[test]
fn the_crates_angles_make_the_turn_asked_for_at_every_corner() {
    // Steps of 30 degrees include the places where the middle angle is a right angle and the other two are one.
    for x in 0..12 {
        for y in 0..12 {
            for z in 0..12 {
                let step = |n: u32| f64::from(n) * std::f64::consts::PI / 6.0;
                let turn = rotation(step(x), step(y), step(z));
                let made = as_the_crate_turns(crate_angles(&turn));
                assert!(close(made, flipped(turn)), "{x} {y} {z}: {made:?} for {turn:?}");
            }
        }
    }
}

#[test]
fn an_oblique_view_splits_into_a_turn_and_a_map_that_make_it_again() {
    for corner in [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        for turn in [identity(), rotation(0.4, 1.9, 3.0), rotation(std::f64::consts::PI, 0.0, 0.0)] {
            let m = view_of(&turn, Some(corner));
            let ([a, b, c], q) = split(&m).unwrap();
            let made: [[f64; 3]; 2] = [q[0].map(|v| a * v), [0, 1, 2].map(|j| b * q[0][j] + c * q[1][j])];
            assert!(made.iter().flatten().zip(m.iter().flatten()).all(|(x, y)| (x - y).abs() < 1.0e-12), "{made:?} {m:?}");
            // A proper turn, not a mirror, and the third row on the viewer's side of the view.
            assert!((dot(cross(q[0], q[1]), q[2]) - 1.0).abs() < 1.0e-12);
            // Turned, the direction the view loses points at the viewer, and away from the corner the depth goes toward.
            let lost: [f64; 3] = [0, 1, 2].map(|i| dot(turn[i], q[2]));
            assert!(lost[2] > 0.0 && lost[0] * corner.0 > 0.0 && lost[1] * corner.1 > 0.0, "{lost:?} for {corner:?}");
        }
    }
}

#[test]
fn the_view_straight_on_is_the_turn_itself() {
    let turn = rotation(0.7, 0.2, 0.1);
    let ([a, b, c], q) = split(&view_of(&turn, None)).unwrap();
    assert!((a - 1.0).abs() < 1.0e-12 && b.abs() < 1.0e-12 && (c - 1.0).abs() < 1.0e-12);
    assert!(close(q, turn));
}
