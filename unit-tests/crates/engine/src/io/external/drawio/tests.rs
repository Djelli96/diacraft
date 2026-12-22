use super::*;

#[test]
fn a_root_is_claimed_in_its_forms_and_nothing_else_is() {
    for (text, form) in [
        ("%3CmxGraphModel%3E%3Croot%3E", Some(Form::Encoded)),
        ("  \r\n%3cmxgraphmodel%20dx%3D%220%22", Some(Form::Encoded)),
        ("%3Cmxfile%20host%3D%22x%22%3E", Some(Form::Encoded)),
        ("%3CmxfileX%3E", None),
        ("%3CmxGraphModel", None),
        ("%3Cdiv%3E", None),
        ("<mxGraphModel><root/></mxGraphModel>", Some(Form::Bare)),
        ("<?xml version=\"1.0\"?>\n<!-- a -->\n<mxfile><diagram/></mxfile>", Some(Form::Bare)),
        ("\u{FEFF}<diagram name=\"a\"/>", Some(Form::Bare)),
        ("<mxlibrary>[]</mxlibrary>", None),
        ("<svg xmlns=\"http://www.w3.org/2000/svg\"/>", None),
        ("<note>hi</note>", None),
        ("mxGraphModel", None),
        ("", None),
    ] {
        assert_eq!(claim(text), form, "{text:?}");
    }
}

#[test]
fn the_budgets_grow_with_the_bytes_and_never_pass_the_readers() {
    let own = Limits::default();
    let small = limits_for(10, u64::MAX);
    assert_eq!(small.max_read_work, MIN_WORK);
    assert_eq!(small.max_model_bytes, MAX_MODEL_BYTES);
    assert_eq!(small.max_shapes_per_page, crate::draw::MAX_COPY_SHAPES);
    assert_eq!(limits_for(1_000_000, 0).max_read_work, 8_000_000);
    assert_eq!(limits_for(1_000_000, 0).max_model_bytes, 0);
    assert!(limits_for(usize::MAX, u64::MAX).max_read_work <= own.max_read_work);
    assert_eq!(small.max_xml_depth, own.max_xml_depth);
}
