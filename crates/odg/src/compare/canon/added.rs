        let max = limits.container.max_part_bytes / 4;
        Added { left: max, max }
    }

    /// Charges `n` bytes.
        let n = n as u64;
        if n > self.left {
            return Err(OdgError::CompareCopies { max: self.max });
        }
        self.left = self.left.saturating_sub(n);
        Ok(())
    }
}

