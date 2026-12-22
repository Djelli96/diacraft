
/// The most pixels of bitmaps one call takes out of its metafiles: four times the most one picture may hold.

/// What the metafiles of one call have used, of what only they use.
#[derive(Default)]
}

impl Budget {
    /// Refuses, in words that give the count, what is past the most letters and pixels of one call.
        let most = |what: &str, got: u64, max: u64| {
            Problem::failed(format!("the metafiles hold {got} {what} between them, and Convert to Group takes at most {max} in one step"))
        };
        let letters = Limits::CEILING.max_text_chars as u64;
        if self.letters > letters {
            return Err(most("characters of text", self.letters, letters));
        }
        if self.pixels > MAX_PIXELS {
            return Err(most("pixels of pictures", self.pixels, MAX_PIXELS));
        }
        Ok(())
    }
}

