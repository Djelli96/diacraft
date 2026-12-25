use super::MEASURING;

/// The bytes the evidence markers' hook data takes in the program.
pub(in crate::stencil::hooks) fn table_bytes() -> usize {
    size_of_val(&MEASURING) + MEASURING.iter().map(|id| id.len()).sum::<usize>()
}

/// A drag of a measuring handle reads the drawing's masters a few times, however many shapes of the page use them: it does not look the master of each shape up in the list of masters. Catches a
/// lookup by id for each shape, which costs shapes times masters.
#[test]
fn a_drag_of_a_measuring_handle_reads_the_masters_a_few_times_however_many_shapes_use_them() {
    const MASTERS: u32 = 2_000;
    const SHAPES: u32 = 2_000;
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
    let mut place = |master: &str, x: f64| {
        let answer = s.execute("shape.drop", &serde_json::json!({"master": master, "page": 1, "x": x, "y": 2.0})).unwrap();
        u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
    };
    let marker = place("crime-scene-evidence.pistol", 1.0);
    place("crime-scene-evidence.reference-point", 6.0);
    let mut doc = s.document().unwrap().clone();
    for k in 1..=MASTERS {
        doc.masters.push(std::sync::Arc::new(diacraft_doc::Master { id: 1_000 + k, ..diacraft_doc::Master::default() }));
    }
    let shapes = &mut std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes;
    for id in 1..=SHAPES {
        let mut shape = diacraft_doc::Shape::new(1_000 + id);
        shape.master = Some(1_000 + MASTERS);
        shapes.push(std::sync::Arc::new(shape));
    }
    let spec = crate::stencil::find_master("crime-scene-evidence.pistol").unwrap();
    diacraft_doc::work::reset();
    let writes = spec.control_drag_writes(&doc, 1, marker, "Row_1", (0.5, 0.5));
    let reads = diacraft_doc::work::list_reads();
    assert!(writes.is_none(), "the drag ends on no reference point: {writes:?}");
    let linear = 10 * u64::from(MASTERS + SHAPES);
    assert!(reads <= linear, "{SHAPES} shapes and {MASTERS} masters cost {reads} list elements, more than {linear}");
}
