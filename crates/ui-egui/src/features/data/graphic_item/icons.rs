/// The pictures of the icons of the sets, made as they are first drawn, by style and number (1 to 5).
#[derive(Clone, Default)]

impl fmt::Debug for Icons {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Icons").field(&self.0.len()).finish()
    }
