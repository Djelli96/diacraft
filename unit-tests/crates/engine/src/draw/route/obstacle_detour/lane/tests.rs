use super::*;

const DOWN: Flow = Flow { is_level: false };
const ACROSS: Flow = Flow { is_level: true };

#[test]
fn the_lines_of_a_lane_are_its_corners_two_by_two() {
    let lane = [(5.0, 1.5), (5.0, 3.5), (6.0, 3.5), (6.0, 5.5)];
    let lines = lines_of(&lane, DOWN).unwrap();
    assert_eq!(lines, [Line { across: 5.0, from: 1.5, to: 3.5 }, Line { across: 6.0, from: 3.5, to: 5.5 }]);
    assert!(lines_of(&lane[..3], DOWN).is_none(), "an odd number of corners is no lane");
    assert!(lines_of(&vec![(0.0, 0.0); 2 * MAX_LINES + 2], ACROSS).is_none());
}

#[test]
fn a_straight_connector_bends_onto_the_lane_and_off_it() {
    let lines = [Line { across: 3.0, from: 2.0, to: 4.0 }];
    assert_eq!(bent((0.0, 0.0), (6.0, 0.0), &lines), [(0.0, 0.0), (2.0, 3.0), (4.0, 3.0), (6.0, 0.0)]);
}

#[test]
fn an_end_joins_the_lane_along_the_flow_or_across_it_as_it_faces() {
    // The flow along x: an end that faces right goes out to where the lane begins; one that faces up goes across to the lane's line.
    assert_eq!(join((0.0, 0.0), Some(Dir::Right), (2.0, 3.0), ACROSS), Some((2.0, 0.0)));
    assert_eq!(join((0.0, 0.0), Some(Dir::Up), (2.0, 3.0), ACROSS), Some((0.0, 3.0)));
    assert_eq!(join((0.0, 0.0), Some(Dir::Left), (2.0, 3.0), ACROSS), None, "it faces away from the lane");
    assert_eq!(join((0.0, 0.0), Some(Dir::Down), (2.0, 3.0), ACROSS), None);
    assert_eq!(join((0.0, 0.0), None, (2.0, 3.0), ACROSS), Some((2.0, 0.0)));
}

#[test]
fn a_line_holds_the_places_on_it() {
    let line = Line { across: 3.0, from: 2.0, to: 4.0 };
    assert!(holds(&line, (3.0, 3.0)) && holds(&line, (2.0, 3.0)));
    assert!(!holds(&line, (5.0, 3.0)) && !holds(&line, (3.0, 3.5)));
}
