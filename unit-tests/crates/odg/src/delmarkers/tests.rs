use super::*;

fn marker(ms: u32) -> Arc<Shape> {
    let mut s = Shape::new(u32::MAX);
    s.del = true;
    s.master_shape = Some(ms);
    Arc::new(s)
}

fn member(id: u32) -> Arc<Shape> {
    Arc::new(Shape::new(id))
}

fn kinds(shapes: &[Arc<Shape>]) -> Vec<(bool, u32)> {
    shapes.iter().map(|s| (s.del, s.master_shape.unwrap_or(s.id))).collect()
}

#[test]
fn taking_the_markers_out_says_how_many_members_come_before_each_and_putting_them_back_gives_the_list_again() {
    let list = ShapeList::from_vec(vec![marker(1), member(11), marker(2), marker(3), member(12), marker(4)]);
    let mut markers = Markers::default();
    let stripped = strip(&list, (1, Some(10)), 1, &mut markers).unwrap();
    assert_eq!(stripped.iter().map(|s| s.id).collect::<Vec<_>>(), [11, 12]);
    let ats: Vec<(u32, u32)> = markers.of(1, Some(10)).iter().map(|m| (m.at, m.shape.master_shape.unwrap())).collect();
    assert_eq!(ats, [(0, 1), (1, 2), (1, 3), (2, 4)]);
    let mut back: Vec<Arc<Shape>> = stripped.iter().cloned().collect();
    put_back(&mut back, markers.of(1, Some(10)).iter().map(|m| (m.at, Arc::clone(&m.shape))).collect());
    assert_eq!(kinds(&back), kinds(&list.iter().cloned().collect::<Vec<_>>()));
}

#[test]
fn a_place_past_the_members_is_the_end_and_an_element_gives_its_marker_once() {
    let mut shapes = vec![member(11)];
    put_back(&mut shapes, vec![(9, marker(7)), (1, marker(8))]);
    assert_eq!(kinds(&shapes), [(false, 11), (true, 7), (true, 8)], "both come to the end, in the order given");
    let mut old = vec![member(11), marker(7), member(12)];
    put_back(&mut old, vec![(1, marker(7)), (2, marker(7))]);
    assert_eq!(kinds(&old), [(false, 11), (true, 7), (false, 12), (true, 7)], "one marker is the element's, the other the entry's");
}

#[test]
fn a_list_with_no_marker_is_left_as_it_is() {
    let list = ShapeList::from_vec(vec![member(1), member(2)]);
    let mut markers = Markers::default();
    assert!(strip(&list, (1, None), 1, &mut markers).is_none() && !holds(&list));
    assert_eq!(markers, Markers::default());
}
