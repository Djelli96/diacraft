use super::*;

fn gap(path: &[P]) -> f64 {
    let (first, last) = (path.first().unwrap(), path.last().unwrap());
    (last.0 - first.0).hypot(last.1 - first.1)
}

#[test]
fn a_path_that_ends_where_it_begins_has_its_ends_parted_along_the_side_it_meets() {
    // Out to the right, round, and back to the same place from above: the side met is level, so the end moves along x, and the leg before it with it.
    let down = [(2.0, 1.0), (3.0, 1.0), (3.0, 2.0), (2.0, 2.0), (2.0, 1.0)];
    assert_eq!(parted(&down).as_ref(), [(2.0, 1.0), (3.0, 1.0), (3.0, 2.0), (2.0 + APART, 2.0), (2.0 + APART, 1.0)]);
    // Back from the right: the side met is upright.
    let across = [(2.0, 1.0), (2.0, 2.0), (3.0, 2.0), (3.0, 1.0), (2.0, 1.0)];
    assert_eq!(parted(&across).last(), Some(&(2.0, 1.0 + APART)));
    // There and back: the first leg is as the file has it.
    assert_eq!(parted(&[(2.0, 1.0), (3.0, 1.0), (2.0, 1.0)]).as_ref(), [(2.0, 1.0), (3.0, 1.0), (2.0, 1.0 + APART)]);
}

#[test]
fn ends_a_hair_apart_are_not_brought_together() {
    for away in [-APART, -APART / 2.0, 0.0, APART / 2.0] {
        for end in [(2.0 + away * 0.99, 1.0), (2.0, 1.0 + away * 0.99)] {
            for before in [(2.0, 2.0), (3.0, 1.0)] {
                let path = [(2.0, 1.0), (3.0, 1.0), (3.0, 2.0), before, end];
                assert!(gap(&parted(&path)) > 0.9e-5, "{path:?}: {}", gap(&parted(&path)));
            }
        }
    }
}

#[test]
fn every_other_path_is_the_files() {
    for path in [&[][..], &[(1.0, 1.0), (1.0, 1.0)], &[(1.0, 1.0), (2.0, 1.0), (2.0, 2.0)], &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (APART, 0.0)]] {
        assert!(matches!(parted(path), Cow::Borrowed(same) if same == path), "{path:?}");
    }
}

#[test]
fn the_parting_is_more_than_a_closed_outline_and_less_than_anything_seen() {
    const { assert!(APART > diacraft_geom::rules::CLOSED_TOLERANCE && APART < 1.0e-3) };
}
