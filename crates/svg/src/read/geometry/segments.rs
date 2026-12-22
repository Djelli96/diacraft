        self.used = self.used.saturating_add(n);
        if self.used > self.max {
            return Err(ReadError::TooLarge { what: "path segments", limit: self.max });
        }
        Ok(())
    }
}

