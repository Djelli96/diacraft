use super::*;

const SHAPE: Box = ((5.0, 10.0), (1.0, 0.6));
const HOME: Box = ((5.0, 10.0), (10.0, 2.0));
const UNDER: Box = ((5.0, 7.0), (10.0, 1.0));

fn message(link: usize, shape: usize, pool: usize, is_from_shape: bool) -> Message {
    Message { link, shape, pool, is_from_shape }
}

#[test]
fn a_message_runs_straight_between_the_sides_that_face_each_other() {
    let down = paths(&[message(3, 0, 1, true)], &[SHAPE], &[HOME, UNDER]);
    assert_eq!(down, [(3, (5.0, 9.7), (5.0, 7.5))]);
    let over: Box = ((5.0, 13.0), (10.0, 1.0));
    let up = paths(&[message(0, 0, 1, false)], &[SHAPE], &[HOME, over]);
    assert_eq!(up, [(0, (5.0, 12.5), (5.0, 10.3))]);
}

#[test]
fn messages_at_one_side_of_a_shape_share_its_width() {
    let found =
        paths(&[message(0, 0, 1, true), message(1, 0, 1, false), message(2, 1, 1, true)], &[SHAPE, ((8.0, 10.0), (1.0, 0.6))], &[HOME, UNDER]);
    let places: Vec<f64> = found.iter().map(|(_, from, _)| from.0).collect();
    assert_eq!(places.len(), 3);
    assert_eq!(places, [4.75, 5.25, 8.0]);
}

#[test]
fn a_message_with_something_in_its_way_is_left_to_the_routing() {
    let one = [message(0, 0, 1, true)];
    assert!(paths(&one, &[SHAPE, ((5.2, 8.8), (1.4, 0.4))], &[HOME, UNDER]).is_empty(), "a shape of the lane below");
    let beside = |left: f64| paths(&one, &[SHAPE, ((left + 0.5, 8.8), (1.0, 0.4))], &[HOME, UNDER]).first().map(|(_, from, _)| from.0);
    assert_eq!([beside(5.1), beside(5.04), beside(4.7)], [Some(5.0), Some(4.75), None], "one beside the line, and one that is too near it");
    assert!(paths(&one, &[SHAPE], &[HOME, UNDER, ((5.0, 8.2), (10.0, 0.5))]).is_empty(), "another pool");
    assert!(paths(&one, &[SHAPE], &[HOME, ((2.0, 7.0), (3.0, 1.0))]).is_empty(), "a pool that ends before the shape");
    assert!(paths(&one, &[SHAPE], &[HOME, HOME]).is_empty(), "the pool the shape stands in");
    assert!(paths(&[message(0, 7, 1, true), message(1, 0, 9, true)], &[SHAPE], &[HOME, UNDER]).is_empty());
}
