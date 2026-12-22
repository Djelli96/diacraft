struct ShapeOut {
    id: u32,
    sheet: Sheet,
    text: Option<Arc<Text>>,
    foreign: Option<Arc<ForeignData>>,
    /// The rows the cell's properties became, for the fields of its text.
