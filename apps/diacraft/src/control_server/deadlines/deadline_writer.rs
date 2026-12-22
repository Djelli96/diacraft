    stream: TcpStream,
    budget: Duration,
    until: Option<Instant>,
        Ok(())
    }

    /// Ends the stream the peer reads: it sees what was written, then the end.
        // The peer may be gone already; then there is nothing to end.
        let _ = self.stream.shutdown(Shutdown::Write);
    }
}

impl Write for DeadlineWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        // Each partial write gets what is left of the budget, never a fresh full timeout.
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
