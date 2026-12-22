
/// Reads a socket with a time limit on each line: the first byte must come within `idle`, and once it has,
/// the whole line within `line`, however slowly the bytes trickle.
    stream: TcpStream,
    idle: Duration,
    line: Duration,
    until: Option<Instant>,
    waiting_for_first_byte: bool,
    }

    /// Starts the budget of the next line. `buffered`: part of it has already been read, so only the line's
    /// budget applies, never a fresh idle one.
        Ok(())
    }

    /// Reads and throws away what the peer is still sending, for at most `budget` and `at_most` bytes. A socket
    /// closed with the peer's bytes unread is reset, and the reset can take an answer already sent with it:
    /// draining a little first lets the answer arrive, and the end of stream after it.
        let mut left = at_most;
        let mut sink = [0_u8; 16 * 1024];
        while left > 0 {
            if self.stream.set_read_timeout(Some(wait)).is_err() {
                return;
            }
            match self.stream.read(&mut sink) {
                Ok(0) | Err(_) => return,
                Ok(n) => left = left.saturating_sub(u64::try_from(n).unwrap_or(u64::MAX)),
            }
        }
    }
}

impl Read for DeadlineReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let n = self.stream.read(buf)?;
        if n > 0 && self.waiting_for_first_byte {
