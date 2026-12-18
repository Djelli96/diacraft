//! A hidden shape and a hidden connector saved as a draw.io file: `visible="0"` hides the cell, and what it draws when it
//! is shown again is written as for the same cell shown: its outline, its fill, its line and its route.

use crate::drawio_save_shapes::{cell, reopen, save, style_of};

/// A file of one page holding `cells` on its layer.
fn page(cells: &str) -> String {
    format!(
        r#"<mxfile><diagram id="d1" name="One"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/>{cells}</root></mxGraphModel></diagram></mxfile>"#
    )
}

/// A style without the key `key`.
fn without(style: &str, key: &str) -> String {
    style.split(';').filter(|piece| !piece.is_empty() && piece.split('=').next() != Some(key)).map(|piece| format!("{piece};")).collect()
}

/// The `Array` of waypoints of cell `id`, when it has one.
fn waypoints(xml: &str, id: &str) -> Option<String> {
    let element = cell(xml, id);
    let at = element.find("<Array")?;
    let end = element[at..].find("</Array>")? + at;
    Some(element[at..end].to_owned())
}

#[test]
fn a_hidden_shape_saved_as_drawio_keeps_its_outline_fill_and_line() {
    let shown = page(concat!(
        r#"<mxCell id="a" value="A" vertex="1" parent="1" style="ellipse;fillColor=#FF0000;strokeColor=#0000FF;">"#,
        r#"<mxGeometry x="10" y="10" width="100" height="40" as="geometry"/></mxCell>"#,
    ));
    let hidden = shown.replace(r#"vertex="1" parent="1""#, r#"vertex="1" parent="1" visible="0""#);
    let (shown_xml, _) = save(&reopen(&shown));
    let (hidden_xml, _) = save(&reopen(&hidden));
    assert!(cell(&hidden_xml, "s1").contains(r#"visible="0""#), "the shape is written hidden: {hidden_xml}");
    // The same style as the shape that shows, the hidden text's `noLabel` aside: an ellipse filled red with a blue line, not a text box with no fill and no line.
    assert_eq!(without(&style_of(&hidden_xml, "s1"), "noLabel"), style_of(&shown_xml, "s1"), "{hidden_xml}");
}

#[test]
fn a_hidden_connector_saved_as_drawio_keeps_its_route() {
    let shown = page(concat!(
        r#"<mxCell id="a" value="A" vertex="1" parent="1"><mxGeometry x="10" y="10" width="100" height="40" as="geometry"/></mxCell>"#,
        r#"<mxCell id="b" value="B" vertex="1" parent="1"><mxGeometry x="300" y="200" width="100" height="40" as="geometry"/></mxCell>"#,
        r#"<mxCell id="e" value="" edge="1" parent="1" source="a" target="b" style="edgeStyle=orthogonalEdgeStyle;exitX=1;exitY=0.5;entryX=0.5;entryY=0;">"#,
        r#"<mxGeometry relative="1" as="geometry"><Array as="points"><mxPoint x="200" y="100"/></Array></mxGeometry></mxCell>"#,
    ));
    let hidden = shown.replace(r#"edge="1" parent="1""#, r#"edge="1" parent="1" visible="0""#);
    let (shown_xml, _) = save(&reopen(&shown));
    let (hidden_xml, _) = save(&reopen(&hidden));
    assert!(cell(&hidden_xml, "s3").contains(r#"visible="0""#), "the connector is written hidden: {hidden_xml}");
    let route = waypoints(&shown_xml, "s3");
    assert!(route.is_some(), "the shown connector keeps its bends: {shown_xml}");
    assert_eq!(waypoints(&hidden_xml, "s3"), route, "the hidden connector keeps the same bends: {hidden_xml}");
}
