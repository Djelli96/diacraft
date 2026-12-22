#[derive(Clone, Debug, PartialEq)]
pub struct EmfOptions {
    /// The colour of the paper, drawn first; `None` leaves the area transparent.
    pub paper: Option<Rgba>,
    pub text: TextMode,
    pub max_bytes: usize,
    /// EMF+ records beside the GDI records: the file is EMF+ Dual. On by default; off, the file is the GDI records alone, byte for
    /// byte as before.
    pub dual: bool,
}

impl Default for EmfOptions {
    fn default() -> EmfOptions {
