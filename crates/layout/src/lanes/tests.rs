use super::*;

const BANDS: [Band; 4] =
    [Band { middle: 0.5, after: 1.5 }, Band { middle: 2.5, after: 3.5 }, Band { middle: 4.5, after: 5.5 }, Band { middle: 6.5, after: 7.5 }];

#[test]
fn a_lane_changes_its_line_between_two_layers() {
    let lane = lane([(2.0, 1), (3.0, 2)].into_iter(), Some(1), &BANDS);
    assert_eq!(lane.corners, [(2.0, 1.5), (2.0, 3.5), (3.0, 3.5), (3.0, 5.5)]);
    assert_eq!(lane.label, Some((3.0, 4.5)), "the second stand-in, on the line of its layer");
}

#[test]
fn stand_ins_on_one_line_are_one_run() {
    let lane = lane([(2.0, 1), (2.0, 2)].into_iter(), None, &BANDS);
    assert_eq!(lane, Lane { corners: vec![(2.0, 1.5), (2.0, 5.5)], label: None });
}

#[test]
fn a_connector_with_no_stand_in_has_no_lane() {
    assert_eq!(lane(std::iter::empty(), Some(0), &BANDS), Lane::default());
}

#[test]
fn the_room_of_repeated_connectors_is_the_most_any_of_them_asks() {
    let edges = [(0, 1), (1, 0), (0, 1), (2, 2)];
    let clean = [(0, 1), (1, 0)];
    assert_eq!(rooms(&edges, &[1.0, f64::NAN, 3.0, 9.0], &clean), [3.0, 0.0]);
    let one = |p: P| Lane { corners: vec![p], label: None };
    let lanes = [one((1.0, 2.0)), one((3.0, 4.0))];
    assert_eq!(as_given(&edges, &clean, &lanes), [one((1.0, 2.0)), one((3.0, 4.0)), one((1.0, 2.0)), Lane::default()]);
}
