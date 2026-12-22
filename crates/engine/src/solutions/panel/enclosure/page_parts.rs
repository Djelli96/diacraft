/// The parts of one page: its enclosures and the others, each list in the page's order.
#[derive(Clone, Debug, Default)]
    pub grids: Vec<Grid>,
    pub parts: Vec<Part>,
}

impl PageParts {
