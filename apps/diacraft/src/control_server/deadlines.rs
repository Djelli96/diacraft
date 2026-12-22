//! Absolute transport budgets, independent of the time spent running a request: a peer can be slow to
//! start a line, slow to finish it, or slow to read the answer, and each has its own limit.

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::time::{Duration, Instant};

fn deadline(budget: Duration) -> io::Result<Instant> {
    Instant::now().checked_add(budget).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "control transport deadline out of range"))
}

/// What is left of the budget ending at `until`, or a timeout once it has ended (a socket timeout of zero
/// means "never", so zero is not passed on).
fn remaining(until: Option<Instant>) -> io::Result<Duration> {
    until
        .and_then(|d| d.checked_duration_since(Instant::now()))
        .filter(|d| !d.is_zero())
        .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "control transport deadline exceeded"))
}
pub(super) struct DeadlineReader {
}

impl DeadlineReader {
    pub(super) fn new(stream: TcpStream, idle: Duration, line: Duration) -> DeadlineReader {
        DeadlineReader { stream, idle, line, until: None, waiting_for_first_byte: false }
    pub(super) fn begin_line(&mut self, buffered: bool) -> io::Result<()> {
        self.waiting_for_first_byte = !buffered;
        self.until = Some(deadline(if buffered { self.line } else { self.idle })?);
    pub(super) fn drain(&mut self, budget: Duration, at_most: u64) {
        let Ok(until) = deadline(budget) else { return };
            let Ok(wait) = remaining(Some(until)) else { return };
        self.stream.set_read_timeout(Some(remaining(self.until)?))?;
            self.until = Some(deadline(self.line)?);
            self.waiting_for_first_byte = false;
        }
        Ok(n)
    }
}

/// Writes a socket with a time limit on each reply.
pub(super) struct DeadlineWriter {
}

impl DeadlineWriter {
    pub(super) fn new(stream: TcpStream, budget: Duration) -> DeadlineWriter {
        DeadlineWriter { stream, budget, until: None }
    }

    /// Starts the budget of the next reply.
    pub(super) fn begin_reply(&mut self) -> io::Result<()> {
        self.until = Some(deadline(self.budget)?);
    pub(super) fn finish(&self) {
        self.stream.set_write_timeout(Some(remaining(self.until)?))?;
        self.stream.set_write_timeout(Some(remaining(self.until)?))?;
        self.stream.flush()
    }
}
