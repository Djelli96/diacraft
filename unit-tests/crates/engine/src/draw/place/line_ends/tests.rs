use super::*;
use crate::draw::add_connector;

fn doc_with_a_connector(from: (f64, f64), to: (f64, f64)) -> (Document, u32) {
    let mut doc = Document::new_blank();
    let info = add_connector(&mut doc, 1, &End::Point { x: from.0, y: from.1 }, &End::Point { x: to.0, y: to.1 }).unwrap();
    (doc, info.id)
}

fn ends(doc: &Document, id: u32) -> (P, P) {
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at);
    ((reader.number(&sheet, "BeginX"), reader.number(&sheet, "BeginY")), (reader.number(&sheet, "EndX"), reader.number(&sheet, "EndY")))
}

#[test]
fn a_coordinate_left_out_keeps_its_place_and_an_end_already_there_is_no_change() {
    let (mut doc, id) = doc_with_a_connector((2.0, 3.0), (6.0, 3.0));
    assert!(set_end(&mut doc, 1, id, Which::End, Some(7.0), None).unwrap());
    assert_eq!(ends(&doc, id), ((2.0, 3.0), (7.0, 3.0)));
    assert!(set_end(&mut doc, 1, id, Which::Begin, None, Some(1.5)).unwrap());
    assert_eq!(ends(&doc, id), ((2.0, 1.5), (7.0, 3.0)));
    let was = doc.clone();
    assert!(!set_end(&mut doc, 1, id, Which::End, Some(7.0), Some(3.0)).unwrap(), "the place it has");
    assert_eq!(doc, was);
    assert!(set_end(&mut doc, 1, id, Which::End, None, None).unwrap_err().bad_params, "neither coordinate");
}

#[test]
fn the_length_is_set_along_the_direction_the_line_has_and_the_begin_stays() {
    let (mut doc, id) = doc_with_a_connector((1.0, 1.0), (4.0, 5.0));
    assert!(set_length(&mut doc, 1, id, 10.0).unwrap());
    let (begin, finish) = ends(&doc, id);
    assert_eq!(begin, (1.0, 1.0));
    // 3-4-5 scaled to 10: the end is at (1 + 6, 1 + 8).
    assert!((finish.0 - 7.0).abs() < 1e-8 && (finish.1 - 9.0).abs() < 1e-8, "{finish:?}");
    let was = doc.clone();
    assert!(!set_length(&mut doc, 1, id, 10.0).unwrap());
    assert_eq!(doc, was);
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY, MAX_COORD * 2.0] {
        assert!(set_length(&mut doc, 1, id, bad).unwrap_err().bad_params, "{bad}");
    }
}
