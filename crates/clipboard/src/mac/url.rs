
impl UrlData for Url {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn copy(&self) -> Vec<u8> {
        self.0.to_vec()
    }
