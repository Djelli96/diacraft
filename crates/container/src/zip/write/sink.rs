/// at least, and by exactly what a write needs when the eighth is not to be had, so that an archive that fits is not refused for a doubling that
/// does not.
    /// The most bytes it may hold: what a ZIP entry's size field holds.
    room: usize,
    }

    /// Makes room for `more` bytes beyond those held, exactly; `false` when the memory is not had. `step` says which of a write's two
    /// reservations this is.
    fn reserve(&mut self, more: usize, step: bool) -> bool {
        self.out.try_reserve_exact(more).is_ok()
    }
}

impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let stop = |why: Stopped, cell: &std::cell::Cell<Stopped>| {
            cell.set(why);
            Err(std::io::Error::from(std::io::ErrorKind::OutOfMemory))
        };
        if self.out.len().saturating_add(buf.len()) > self.room {
            return stop(Stopped::TooLarge, &self.stopped);
        }
        if self.out.capacity().saturating_sub(self.out.len()) < buf.len() {
            let step = (self.out.len() / 8).max(buf.len());
            if !self.reserve(step, true) && !self.reserve(buf.len(), false) {
                return stop(Stopped::NoMemory, &self.stopped);
            }
        }
        self.out.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

