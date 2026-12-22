//! or radians. The codes of Deg-Min-Sec, Min-Sec and an angle's Seconds are not known yet (census ask), so those three entries are listed, greyed, and the command takes
/// The Measurement units list of a number column, in its order (the order is the one census read, 2026-12-13). The first is the default.
/// The Duration units list of a duration column, in its order (the order is the one census read, 2026-12-13).
/// The currencies the window offers a column: every code of but `SYS`, the system's currency, and `XXX`, which shows no symbol (owner's ruling
/// (a)). `data.columns` takes all of them.
pub fn unit_code(list: &[DataUnit], text: &str) -> Option<&'static str> {
pub fn unit_codes(list: &[DataUnit]) -> String {
mod tests {
        // The duration order is the one census (2026-12-13) read.
    /// The order census (2026-12-13) read in the reference's Measurement units list.
    /// The order census (2026-12-13) read in the reference's Duration units list.
}
