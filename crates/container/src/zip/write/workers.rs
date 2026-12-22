#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Workers {
    /// The most threads: 1 is the single-threaded path, which makes no thread.
    pub threads: usize,
    pub window: usize,
}

impl Workers {
    /// The window of [`Workers::new`]: 128 MiB.
    pub const WINDOW: usize = 128 * 1024 * 1024;

    /// One thread: the entries are added one after another by the caller's thread.
    pub const ONE: Workers = Workers { threads: 1, window: 0 };

    /// `threads` threads and the default window.
    pub fn new(threads: usize) -> Workers {
        Workers { threads, window: Workers::WINDOW }
    }
}

