pub(crate) fn declared_row_of(doc: &Document, page: u32, id: u32, row: &str) -> Option<RowBehaviour> {
    row_of(&declared_rows_of(doc, page, id), row)
}

