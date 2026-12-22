use super::{count_points, is_curve_count, read};
use crate::limits::MAX_POINTS_EACH;
use crate::value::Point;

fn at(x: f64, y: f64) -> Point {
    Point { x, y }
}

#[test]
fn the_two_arrow_points_come_in_either_order() {
    let (path, more) = read("e,162,20 s,38,20 48,20 80,20 120,20 152,20").unwrap();
    assert!(!more);
    assert_eq!((path.begin(), path.finish()), (Some(at(38.0, 20.0)), Some(at(162.0, 20.0))));
    assert_eq!(path.points.len(), 4);
    assert_eq!(read("s,38,20 e,162,20 48,20 80,20 120,20 152,20").unwrap().0, path);
}

#[test]
fn without_arrow_points_the_curves_run_from_end_to_end() {
    let (path, _) = read("45,72 63,60\n81,48   92,40").unwrap();
    assert_eq!((path.begin(), path.finish()), (Some(at(45.0, 72.0)), Some(at(92.0, 40.0))));
}

#[test]
fn the_first_of_several_paths_is_read_and_the_rest_are_told() {
    let (path, more) = read("45,72 63,60 81,48 92,40;45,70 60,60 80,50 92,42").unwrap();
    assert!(more);
    assert_eq!(path.points.first(), Some(&at(45.0, 72.0)));
    assert!(!read("45,72 63,60 81,48 92,40; ").unwrap().1, "nothing follows the mark");
}

#[test]
fn what_is_no_chain_of_curves_is_no_path() {
    for none in [
        "",
        "1,1",
        "1,1 2,2 3,3",
        "1,1 2,2 3,3 4,4 5,5",
        "45,72 63,60 81,48 nan,40",
        "1,1 2,2 3,3 x",
        "e,1,1 e,2,2 1,1 2,2 3,3 4,4",
        "1,1 2,2 s,0,0 3,3 4,4",
    ] {
        assert_eq!(read(none), None, "{none}");
    }
    assert_eq!([0, 1, 3, 4, 5, 6, 7, usize::MAX].map(is_curve_count), [false, false, false, true, false, false, true, false]);
}

#[test]
fn a_path_of_more_points_than_an_edge_may_have_is_none() {
    let of = |points: usize| "1,1 ".repeat(points);
    let most = (1..=MAX_POINTS_EACH).rev().find(|n| is_curve_count(*n)).unwrap();
    assert!(most >= 10_000 - 3);
    assert_eq!(read(&of(most)).unwrap().0.points.len(), most);
    assert!(read(&of(most + 3)).is_none());
    assert_eq!(count_points("e,1,1 1,1 2,2;3,3"), 4);
}
