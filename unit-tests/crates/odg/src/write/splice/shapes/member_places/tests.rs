}

/// The member position pass sees the newly emitted markup before the file is committed. An unedited marker requires no splice.
#[test]
fn a_refused_first_member_position_edit_is_reported_and_can_be_retried() {
    let original = concat!(
        r#"xmlns:dcx="urn:app.diacraft:extension" xmlns:q="urn:example:kept" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
        r#"<office:automatic-styles><style:style style:name="pos" style:family="graphic"><style:graphic-properties q:keep="untouched" dcx:version="1" dcx:id="7" "#,
        r#"dcx:cells="&lt;Sheet>&lt;Cell N=&quot;PinX&quot; F=&quot;Width*2&quot; V=&quot;2&quot; U=&quot;IN&quot;/>&lt;/Sheet>" dcx:member-positions="1 2 - - - - -"/></style:style></office:automatic-styles>"#,
        r#"<office:body><office:drawing><draw:page draw:name="Page1"><draw:g><draw:rect svg:x="1in" svg:y="1in" svg:width="1in" svg:height="1in"/>"#,
        r#"<draw:rect draw:style-name="pos" svg:x="2.5in" svg:y="1in" svg:width="1in" svg:height="1in"/></draw:g></draw:page></office:drawing></office:body></office:document>"#
    );
    let limits = Limits::default();
    let (doc, read) = crate::read(original.as_bytes(), &limits).unwrap();
    let group = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    let measure = |xml: &str| {
        let mut work = WriteWork { member_positions: true, ..WriteWork::default() };
        work.member_group_edits.insert((0, group.id));
    };

    // Moving only the group's left edge changes the other member's relative X from 2 to 1.5 inches.
    let changed = original.replace(r#"svg:x="1in""#, r#"svg:x="1.5in""#);
    assert!(matches!(refused, Err(WriteError::Limit { what: "memory for the edits to a part", max: 0 })), "{refused:?}");

    let expected = changed.replace("1 2 - - - - -", "1 1.5e0 - - - - -");
    assert_eq!(measure(&changed).unwrap().unwrap(), expected.as_bytes());
    assert!(measure(&expected).unwrap().is_none());
}
