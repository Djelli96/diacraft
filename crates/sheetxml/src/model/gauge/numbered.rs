/// A sink that numbers each byte string by its allocation, and keeps and reads none of it.
#[derive(Default)]

impl BlobSink for Numbered {
    fn put(&mut self, bytes: &Arc<[u8]>, _media_type: &str) -> Result<BlobId, CodecError> {
        let next = u32::try_from(self.0.len()).unwrap_or(u32::MAX);
        Ok(BlobId(*self.0.entry((Arc::as_ptr(bytes).cast::<u8>().addr(), bytes.len())).or_insert(next)))
    }
