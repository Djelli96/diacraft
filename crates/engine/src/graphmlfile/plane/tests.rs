use diacraft_graphml::Geometry;

use super::Plane;

#[test]
fn the_upper_left_of_the_file_is_the_upper_left_of_the_page() {
    let plane = Plane::new(-72.0, 144.0);
    assert_eq!(plane.on_page((-72.0, 144.0)), (0.0, 0.0));
    assert_eq!(plane.on_page((0.0, 0.0)), (1.0, 2.0));
    let place = plane.place(&Geometry { x: -72.0, y: 0.0, width: 144.0, height: 36.0 });
    assert_eq!((place.centre, place.size), ((1.0, 1.75), (2.0, 0.5)));
}
