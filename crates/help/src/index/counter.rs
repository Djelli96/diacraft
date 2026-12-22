}

impl Counter {
    /// Adds the words of `text` into `into`; false once the budget is spent (the rest of `text` is not read).
        if self.budget == 0 {
            self.truncated = true;
            return false;
        }
        let folded = fold(text, casing);
        for word in words(&folded) {
            if self.budget == 0 {
                self.truncated = true;
                return false;
            }
            self.budget -= 1;
            *into.entry(word.to_owned()).or_insert(0) += 1;
        }
        true
    }
}

