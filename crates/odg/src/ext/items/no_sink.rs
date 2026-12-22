
impl diacraft_sheetxml::model::BlobSink for NoSink {
    fn put(&mut self, _: &Arc<[u8]>, _: &str) -> Result<BlobId, CodecError> {
        Err(CodecError::Malformed { part: "item".to_owned(), why: "a fragment that holds bytes" })
    }
}

