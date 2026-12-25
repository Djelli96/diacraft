//! A new connector's route rides unless a read of its written path gives it back: one on the file's grid carries nothing, and one off it carries its rows.

use diacraft_doc::Shape;

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{custom, open, open_bytes, real};
use crate::write::shapes::write_new::{PAGE_HEIGHT_CM, connector, push_shape, with_side_middles};

/// **A new connector's route rides unless a read of its path gives it back**: one along its ends with every point on the file's grid of
/// 0.01 mm carries nothing, and one whose begin is off the grid (2.0127 cm) carries its rows, which come back as the model has them, to the last digit.
#[test]
fn a_new_connectors_route_rides_unless_a_read_of_its_path_gives_it_back() {
    let route_of = |shape: &Shape| shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").cloned().collect::<Vec<_>>();
    for (begin, rides) in [(2.0, false), (2.0127, true)] {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let id = o.index.next_id(0).unwrap();
        let shape = with_side_middles(connector(id, (begin, PAGE_HEIGHT_CM - 4.0, 6.0, PAGE_HEIGHT_CM - 4.0)));
        let model = route_of(&shape);
        push_shape(&mut o.doc, shape);
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("begin {begin}: {e}"));
        assert_eq!(saved.work.read_back_bytes > 0, rides, "begin {begin}: the route rides: {}", saved.work.read_back_bytes);
        if rides {
            let back = open_bytes(saved.bytes);
            let read = back.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.sheet.cell("BeginX").is_some()).unwrap().clone();
            assert_eq!(route_of(&read), model, "begin {begin}: the rows come back as the model has them");
        }
    }
}
