//! A lock on a file, held until it is dropped.

use std::fs;
use std::path::Path;
use std::time::Duration;

/// How long between two tries for a lock.
const LOCK_WAIT: Duration = Duration::from_millis(10);

/// A lock on a file, held until it is dropped. Without one (the file cannot be made, the platform has no locks) what asked for it goes on.
pub(crate) struct Lock(Option<fs::File>);

impl Lock {
    /// The lock on `path`, tried for `tries` times, ten milliseconds apart. `None` when another program held it all that time.
    pub(crate) fn take(path: &Path, tries: u32) -> Option<Lock> {
        let Ok(file) = fs::OpenOptions::new().create(true).truncate(false).write(true).open(path) else { return Some(Lock(None)) };
        for _ in 0..tries {
            match file.try_lock() {
                Ok(()) => return Some(Lock(Some(file))),
                Err(fs::TryLockError::WouldBlock) => std::thread::sleep(LOCK_WAIT),
                Err(fs::TryLockError::Error(_)) => return Some(Lock(None)),
            }
        }
        None
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        if let Some(file) = &self.0 {
            // Closing the file lets go of the lock as well; this only says so first.
            let _ = file.unlock();
        }
    }
}
