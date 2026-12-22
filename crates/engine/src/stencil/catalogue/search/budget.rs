/// The most masters one search looks at, over all the stencils.
pub const MAX_SEARCHED_MASTERS: usize = 100_000;
        Budget { masters: MAX_SEARCHED_MASTERS, bytes: MAX_SEARCHED_BYTES, stop: None }
    }

    /// Takes the room for one master that is read from `bytes` bytes of text → whether there was room. A refusal is remembered and every later one is the same, so a search
    /// that is out of room reads nothing more.
        if self.stop.is_some() {
            return false;
        }
        if self.masters == 0 {
            self.stop = Some(Stop::Masters);
            return false;
        }
        if bytes > self.bytes {
            self.stop = Some(Stop::Bytes);
            return false;
        }
        self.masters -= 1;
        self.bytes -= bytes;
        true
    }
}

