use super::*;

fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect { x, y, width, height }
}

#[test]
fn a_member_is_measured_from_its_groups_left_side_and_bottom() {
    let group = Frame { rect: rect(100.0, 100.0, 200.0, 100.0), rotation: 0.0 };
    let (x, y) = member_pin(&group, &rect(120.0, 110.0, 40.0, 30.0));
    assert!((x - 0.4).abs() < 1e-9 && (y - 0.75).abs() < 1e-9, "{x} {y}");
}

#[test]
fn a_member_of_a_turned_group_is_turned_back_about_the_groups_centre() {
    let group = Frame { rect: rect(100.0, 100.0, 200.0, 100.0), rotation: 90.0 };
    // A member 30 px right of and 5 px above the centre (200, 150) on the page: turned back a quarter anticlockwise it is 5 px left of and 30 px above the centre.
    let (x, y) = member_pin(&group, &rect(220.0, 135.0, 20.0, 20.0));
    assert!((x - 0.95).abs() < 1e-9 && (y - 0.8).abs() < 1e-9, "{x} {y}");
}

#[test]
fn a_turn_and_the_turn_back_are_the_identity_and_the_quarters_are_exact() {
    let p = Pt { x: 13.0, y: -7.0 };
    for degrees in [0.0, 30.0, 90.0, 180.0, 270.0, 450.0, -90.0, 1234.5] {
        let there = turn(p, degrees);
        let back = turn(there, -degrees);
        assert!((back.x - p.x).abs() < 1e-9 && (back.y - p.y).abs() < 1e-9, "{degrees}");
    }
    assert_eq!(turn(Pt { x: 30.0, y: -5.0 }, -90.0), Pt { x: -5.0, y: -30.0 });
    assert_eq!(turn(p, f64::NAN), p);
}

#[test]
fn a_page_pin_flips_y_against_the_pages_height() {
    let (x, y) = page_pin(Pt { x: -850.0, y: 0.0 }, 22.0, &rect(100.0, 200.0, 120.0, 60.0));
    assert!((x - 10.1).abs() < 1e-9 && (y - 19.7).abs() < 1e-9);
}
