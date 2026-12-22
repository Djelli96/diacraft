#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileStamp {
    /// `None` where the system gives no modified time: the size is all there is to compare.
    modified: Option<SystemTime>,
}

impl FileStamp {
    /// The stamp of a file whose metadata this is.
        FileStamp { len: meta.len(), modified: meta.modified().ok() }
    }

    /// The stamp of a file that has a size and no modified time: one in memory ([`crate::memfs`]), which is compared by its size alone.
    pub(crate) fn sized(len: u64) -> FileStamp {
        FileStamp { len, modified: None }
    }

    /// The stamp of the regular file at `path` now (a link is followed, as a read follows it); `None` when it is not there or not a file.
        if crate::memfs::active() {
            return crate::memfs::stamp(path);
        }
        std::fs::metadata(path).ok().filter(std::fs::Metadata::is_file).map(|meta| FileStamp::of(&meta))
    }
}

