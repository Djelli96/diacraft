use super::*;
use crate::draw::connectors::EndFacts;

fn facts(dir: Option<first_try::Dir>, quad: Option<route_clear::Quad>, whole: bool) -> EndFacts {
    EndFacts { dir, outline_point: false, quad, whole }
}

#[test]
fn an_end_leaves_the_way_its_point_faces_or_any_way() {
    let at = Point::new(1.0, 2.0);
    for (dir, way) in
        [(first_try::Dir::Right, Dir::Right), (first_try::Dir::Up, Dir::Up), (first_try::Dir::Left, Dir::Left), (first_try::Dir::Down, Dir::Down)]
    {
        assert_eq!(starts(at, &facts(Some(dir), None, false)), [(at, Some(way))]);
    }
    assert_eq!(starts(at, &facts(None, None, false)), [(at, None)]);
}

#[test]
fn an_end_glued_to_the_whole_of_a_box_leaves_from_where_it_is_and_from_the_middle_of_each_other_side() {
    let quad = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];
    let at = Point::new(2.0, 0.5);
    let found = starts(at, &facts(Some(first_try::Dir::Right), Some(quad), true));
    assert_eq!(
        found,
        [
            (at, Some(Dir::Right)),
            (Point::new(1.0, 1.0), Some(Dir::Up)),
            (Point::new(0.0, 0.5), Some(Dir::Left)),
            (Point::new(1.0, 0.0), Some(Dir::Down))
        ]
    );
    assert_eq!(starts(at, &facts(Some(first_try::Dir::Right), Some(quad), false)).len(), 1, "an end glued to a point leaves from it");
    let turned = [(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)];
    assert_eq!(starts(at, &facts(Some(first_try::Dir::Right), Some(turned), true)).len(), 1, "a box that is turned has no level and upright sides");
}

#[test]
fn a_route_costs_its_length_and_its_bends_and_two_alike_take_the_one_of_fewer_bends() {
    // Two bends over the tops against four from the facing sides, at a clearance of 0.1875 above and 0.125 beside.
    let over = [(2.25, 7.0), (2.25, 7.1875), (6.25, 7.1875), (6.25, 7.0)];
    let facing = [(3.25, 6.5), (3.375, 6.5), (3.375, 7.1875), (5.125, 7.1875), (5.125, 6.5), (5.25, 6.5)];
    assert_eq!(price(&over, 0.5), (5.375, 2));
    assert_eq!(price(&facing, 0.5), (5.375, 4));
}
