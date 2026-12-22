
impl Budget {
    /// Takes `n` of the work, or says the scene costs too much.
        self.0 = self.0.checked_sub(n).ok_or(Unfit::Unreadable)?;
        Ok(())
    }
}
