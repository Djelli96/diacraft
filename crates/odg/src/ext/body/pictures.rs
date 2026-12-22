
/// The pictures a document file lists, by the number each is named by: what the codec asks for the bytes of a picture it reads.
#[derive(Default)]

impl BlobSource for Pictures {
    fn get(&self, id: BlobId) -> Option<Arc<[u8]>> {
        self.0.get(&id.0).cloned()
    }
}

