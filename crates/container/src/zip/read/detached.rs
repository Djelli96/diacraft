/// An [`Archive`] that holds none of the bytes it was read from ([`Archive::detach`]): the rows, what was judged of them, which have been read and what
/// that came to. It is the archive again once it is given the same bytes ([`Detached::attach`]).
pub struct Detached {
}

impl Detached {
    /// The archive again, over `bytes`, which are the bytes it was read from. Nothing is read: the directory is the one that was judged, and the
    /// package total is where it was left. Bytes of another length are `zip_corrupt`.
    pub fn attach(self, bytes: &[u8]) -> Result<Archive<'_>, ContainerError> {
        if bytes.len() != self.len {
            return Err(corrupt("the bytes are not the ones the archive was read from".to_owned()));
        }
        Ok(Archive {
            bytes,
            entries: self.entries,
            read: self.read,
            rows: self.rows,
            after: self.after,
            directory_start: self.directory_start,
            starts: self.starts,
            tail: self.tail,
            max_ratio: self.max_ratio,
            max_package_bytes: self.max_package_bytes,
            total: self.total,
            scratch: Vec::new(),
        })
    }
}
