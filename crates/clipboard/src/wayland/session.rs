
impl Compositor for Session {
    fn mime_types(&self) -> Result<Vec<String>, paste::Error> {
        paste::get_mime_types_ordered(ClipboardType::Regular, Seat::Unspecified)
    }

    fn contents(&self, mime: &str) -> Result<OwnedFd, paste::Error> {
        paste::get_contents(ClipboardType::Regular, Seat::Unspecified, PasteType::Specific(mime)).map(|(pipe, _)| OwnedFd::from(pipe))
    }
}
