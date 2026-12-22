#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanKind {
    /// An element, with everything in it, from its `<` to the `>` that closes it (or ends it, if it is written empty).
    Element,
    /// Text, character references included: a run of them is one child, as the tree makes one.
    Text,
    /// A CDATA section.
    CData,
    /// A comment.
    Comment,
    /// A processing instruction.
    Pi,
}
        match node {
            Node::El(_) => SpanKind::Element,
            Node::Text(_) => SpanKind::Text,
            Node::CData(_) => SpanKind::CData,
            Node::Comment(_) => SpanKind::Comment,
            Node::Pi { .. } => SpanKind::Pi,
        }
    }
