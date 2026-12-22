use super::route::P;
use crate::stencil::number_text;

pub(super) mod cubic;
pub(super) const BOW_UNIT: &str = "DL";
pub(super) fn length(n: f64) -> Cell {
pub(super) fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

pub(super) fn put(row: &mut Row, name: &str, cell: Cell) {
pub(super) fn polyline_text(via: &[P]) -> String {
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        assert_curve(
            &[(1.0, 1.0), (2.0, 1.0), (2.0, 4.0), (3.0, 4.0)],
            &[(1.0, 1.0), (2.0, 1.0), (2.0, 4.0), (3.0, 4.0)],
            &[0.0, 0.0, 0.0, 0.0, 1.2019],
        );
}
