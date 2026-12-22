
impl BlobSource for NoBlobs {
    fn get(&self, _: BlobId) -> Option<Arc<[u8]>> {
        None
    }
}

