use super::*;

#[test]
fn a_connector_that_passes_no_layer_keeps_no_lane_and_the_request_says_whether_straight_connectors_bend() {
    let lane = |corners: Vec<(f64, f64)>| Lane { corners, label: None };
    let kept_lanes = kept(&[7, 8], vec![lane(Vec::new()), lane(vec![(1.0, 2.0), (1.0, 4.0)])], false);
    assert_eq!(kept_lanes.lanes.keys().copied().collect::<Vec<_>>(), [8]);
    assert!(!kept_lanes.bend_straight);
    assert!(kept(&[8], vec![lane(vec![(1.0, 2.0), (1.0, 4.0)])], true).bend_straight);
}
