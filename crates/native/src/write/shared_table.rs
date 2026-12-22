/// A table shared between the codec's save, which numbers and reads blobs through it, and the writer, which reads it when the first part is handed over.
#[derive(Clone)]

impl BlobSink for SharedTable {
    fn put(&mut self, bytes: &Arc<[u8]>, media_type: &str) -> Result<BlobId, CodecError> {
        self.0.borrow_mut().put(bytes, media_type)
    }
}

impl BlobSource for SharedTable {
    fn get(&self, id: BlobId) -> Option<Arc<[u8]>> {
        self.0.borrow().get(id)
    }
}
