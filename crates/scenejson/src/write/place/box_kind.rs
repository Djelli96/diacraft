/// The three elements that are a box with an outline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxKind {
    Rectangle,
    Ellipse,
    Diamond,
}
impl BoxKind {
        match self {
            BoxKind::Rectangle => "rectangle",
            BoxKind::Ellipse => "ellipse",
            BoxKind::Diamond => "diamond",
        }
    }
}

