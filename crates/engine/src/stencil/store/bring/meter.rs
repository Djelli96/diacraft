        self.used = self.used.saturating_add(n);
        if self.used > self.budget { Err(Refusal::TooBig) } else { Ok(()) }
    }
}

