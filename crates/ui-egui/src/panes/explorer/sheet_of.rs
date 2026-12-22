/// The object whose ShapeSheet a row's menu opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    Document,
    Page(u32),
    Shape { page: u32, id: u32 },
    Style(u32),
    Master(u32),
}

impl SheetOf {
        match node {
            Node::Page(id) => Some(SheetOf::Page(id)),
            Node::Shape { page, id } => Some(SheetOf::Shape { page, id }),
            Node::Style(id) => Some(SheetOf::Style(id)),
            Node::Master(id) => Some(SheetOf::Master(id)),
            _ => None,
        }
    }
}

