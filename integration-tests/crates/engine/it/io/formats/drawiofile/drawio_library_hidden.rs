
/// A file of one page holding `cells` on its layer.
fn page(cells: &str) -> String {
    format!(
        r#"<mxfile><diagram id="d1" name="One"><mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/>{cells}</root></mxGraphModel></diagram></mxfile>"#
    )
}

