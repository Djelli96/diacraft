//! Reading another program's data from a pipe, with a cap on its bytes and a deadline: the owner writes at its own pace, may write without end, or not at all.

use std::io::{ErrorKind, Read};
use std::os::fd::AsFd;
use std::time::Instant;

use rustix::event::{PollFd, PollFlags, Timespec, poll};

use crate::ClipboardError;

/// The bytes asked of the pipe at once.
const CHUNK: usize = 64 * 1024;

/// All of `reader` until it ends, at most `cap` bytes, by `deadline`.
pub fn read_capped(mut reader: impl Read + AsFd, cap: usize, deadline: Instant) -> Result<Vec<u8>, ClipboardError> {
    let mut data = Vec::new();
    let mut buffer = vec![0; CHUNK];
    loop {
        // Looked at each time round, so that an owner that keeps writing a little cannot put the end off.
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ClipboardError::Timeout);
        }
        let timeout = Timespec::try_from(left).map_err(|_| ClipboardError::Failed("the wait is too long".to_owned()))?;
        let ready = {
            let mut waits = [PollFd::new(&reader, PollFlags::IN)];
            match poll(&mut waits, Some(&timeout)) {
                Ok(n) => n > 0,
                Err(rustix::io::Errno::INTR) => false,
                Err(why) => return Err(ClipboardError::Failed(format!("waiting for the clipboard's owner: {why}"))),
            }
        };
        if !ready {
            continue;
        }
        match reader.read(&mut buffer) {
            Ok(0) => return Ok(data),
            Ok(n) if n > cap.saturating_sub(data.len()) => return Err(ClipboardError::TooLarge { limit: cap }),
            Ok(n) => data.extend_from_slice(buffer.get(..n).unwrap_or_default()),
            Err(why) if matches!(why.kind(), ErrorKind::Interrupted | ErrorKind::WouldBlock) => {}
            Err(why) => return Err(ClipboardError::Failed(format!("reading the clipboard: {why}"))),
        }
    }
}
