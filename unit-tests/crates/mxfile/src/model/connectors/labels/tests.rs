use super::*;

fn pt(x: f64, y: f64) -> Pt {
    Pt { x, y }
}

fn near(a: Pt, b: Pt) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
}

#[test]
fn a_label_is_a_share_along_the_way_and_a_distance_to_the_left_of_it() {
    let line = [pt(0.0, 0.0), pt(200.0, 0.0)];
    let way = Way::new(&line);
    assert!(near(way.place(-0.5, 10.0, pt(0.0, 0.0), true), pt(50.0, -10.0)), "a quarter along, above the line");
    assert!(near(way.place(0.0, 10.0, pt(0.0, 0.0), true), pt(100.0, -10.0)));
    let back = [pt(200.0, 0.0), pt(0.0, 0.0)];
    assert!(near(Way::new(&back).place(-0.5, 10.0, pt(0.0, 0.0), true), pt(150.0, 10.0)), "drawn the other way it is below");
    assert!(near(way.place(1.0, 0.0, pt(3.0, -4.0), true), pt(203.0, -4.0)), "the offset is added on the page");
}

#[test]
fn the_distance_along_is_a_whole_px_for_draw_io_and_not_for_a_label_tied_by_formula() {
    let line = [pt(0.0, 0.0), pt(223.6, 0.0)];
    let way = Way::new(&line);
    assert!(near(way.place(0.0, 0.0, pt(0.0, 0.0), true), pt(112.0, 0.0)), "111.8 is 112");
    assert!(near(way.place(0.0, 0.0, pt(0.0, 0.0), false), pt(111.8, 0.0)));
}

#[test]
fn a_label_on_a_bent_route_is_on_the_segment_that_holds_its_distance() {
    let bent = [pt(0.0, 0.0), pt(100.0, 0.0), pt(100.0, 100.0)];
    let way = Way::new(&bent);
    assert!((way.length() - 200.0).abs() < 1e-9);
    // 150 along: 50 down the second segment, going down (dx 0, dy 1): the normal (dy, -dx) is (1, 0), to the right on the page.
    assert!(near(way.place(0.5, 5.0, pt(0.0, 0.0), true), pt(105.0, 50.0)));
    assert!(near(way.place(0.5, 0.0, pt(0.0, 0.0), true), pt(100.0, 50.0)));
    // 100 along is the corner, which belongs to the segment that ends there, going right: the left of the way is up.
    assert!(near(way.place(0.0, 5.0, pt(0.0, 0.0), true), pt(100.0, -5.0)));
}

#[test]
fn a_route_of_no_length_or_no_points_puts_the_label_at_its_start_and_nothing_is_a_number() {
    let dot = [pt(5.0, 6.0), pt(5.0, 6.0)];
    assert!(near(Way::new(&dot).place(0.3, 9.0, pt(1.0, 1.0), true), pt(6.0, 7.0)));
    assert!(near(Way::new(&[]).place(0.3, 9.0, pt(1.0, 1.0), true), pt(1.0, 1.0)));
    let line = [pt(0.0, 0.0), pt(10.0, 0.0)];
    let way = Way::new(&line);
    assert!(near(way.place(f64::NAN, f64::NAN, pt(0.0, 0.0), true), pt(5.0, 0.0)), "x that is no number is the middle, y no distance");
    assert!(near(way.place(-9.0, 0.0, pt(0.0, 0.0), true), pt(0.0, 0.0)), "past the start");
    assert!(near(way.place(9.0, 0.0, pt(0.0, 0.0), true), pt(10.0, 0.0)), "past the end");
}
