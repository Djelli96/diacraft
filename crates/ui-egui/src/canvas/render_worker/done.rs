pub struct Done {
    pub serial: u64,
    /// How long drawing took.
    pub took: Duration,
    /// The picture, or the message of the panic that stopped it. The pixels were taken out ([`Done::image`]), so `rgba_premul` is empty;
    /// the size and what was left out are here.
    pub result: Result<Rendered, String>,
    /// The picture as an egui image, made on the worker's thread. `None` for a frame that was stopped, refused or failed.
    pub image: Option<ColorImage>,
    /// How many pixels of the picture are not clear (counted on the worker's thread).
    pub lit: usize,
}

impl Done {
    /// An answer that is a failure or has no picture.
