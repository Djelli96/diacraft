const TABLE: &str = include_str!("subject_words.tsv");
pub(super) fn of(stencil: &str) -> &'static str {
mod tests {
    /// The stencils with no subject words (census): every one of their shapes is found by its own name and search words alone.
    /// Arrow Shapes alone has no line: census read its shapes carrying no subject words.
        let shipped: Vec<&str> = crate::stencil::registered()
    /// Basic Shapes holds `shapes`, which no other row may hold; the Electrical Engineering rows whose shapes the census read found without `electrical` do not hold it, and the rows it
}
