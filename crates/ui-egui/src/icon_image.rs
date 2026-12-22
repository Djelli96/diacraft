/// What a bitmap's header says: its sides, depth, whether its rows run from the top, and where its palette and rows are.
struct Dib<'a> {
    width: usize,
    height: usize,
    bits: usize,
    top_down: bool,
    palette: &'a [u8],
    rows: &'a [u8],
    stride: usize,
    /// The 1-bit mask under the rows (an icon's), whose set bits are clear pixels.
    mask: Option<&'a [u8]>,
    mask_stride: usize,
}

    fn pixel(&self, row: &[u8], x: usize) -> Option<[u8; 4]> {
    fn masked(&self, x: usize, y: usize) -> bool {
mod tests {
    #![allow(clippy::unwrap_used)]

    pub(crate) fn ico_32() -> Vec<u8> {
    /// A 4 by 4 PNG of one colour.
    pub(crate) fn png_4x4(rgba: [u8; 4]) -> Vec<u8> {
    #[test]
}
