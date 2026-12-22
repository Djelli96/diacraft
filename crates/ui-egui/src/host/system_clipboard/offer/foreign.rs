/// The read of another program's formats.
#[derive(Debug)]

impl Foreign {
    /// Passes over the format read: the next is tried, and `why` is said when nothing is pasted, unless an earlier format's words are kept.
        self.passed = self.passed.take().or(Some(why));
    }

    /// Ends the read once no format is left to try: with what the list of files gave if it held no picture, else with the reasons the formats gave.
        if self.probe.is_some() || !self.candidates.is_empty() {
            return None;
        }
        match self.deferred.take() {
            Some(Deferred::Content(found)) => {
                self.phase = match before {
                    Some(before) => Phase::Counted { before, found },
                    None => Phase::Listing { found },
                };
                None
            }
            Some(Deferred::Nothing(why)) => {
                self.why = self.why.take().or(why);
                Some(self.nothing())
            }
            Some(Deferred::Offer(offer)) => Some(offer),
            None => Some(self.nothing()),
        }
    }

    /// What a read that pasted nothing says: why the first format passed over could not be pasted, else why the formats held nothing or were not read.
    fn nothing(&mut self) -> ShapesOffer {
        self.passed.take().or_else(|| self.why.take()).map_or(ShapesOffer::Other, ShapesOffer::Refused)
    }
}

