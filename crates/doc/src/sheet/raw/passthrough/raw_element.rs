/// An element kept whole: its name as written (prefix included), its attributes (the `xmlns` declarations among them) and
/// everything inside it.
pub struct RawElement {
    pub name: Arc<str>,
    pub attrs: RawAttrs,
    pub children: Vec<RawNode>,
}

            .iter()
            .filter_map(|node| match node {
                RawNode::Text(text) => Some(&**text),
                _ => None,
            })
            .collect()
