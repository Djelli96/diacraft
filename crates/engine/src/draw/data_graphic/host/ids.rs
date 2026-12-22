}

impl Ids {
    /// The lowest suffix of a `visDGField` row that no data graphic of the drawing has; it is taken.
        saved::lowest_free(&mut self.suffixes)
    }

    /// Takes `count` ids in a row and gives the first.
        let first = self.next.checked_add(1);
        let last = u32::try_from(count).ok().and_then(|n| self.next.checked_add(n));
        match (first, last) {
            (Some(first), Some(last)) => {
                self.next = last;
                Ok(first)
            }
            _ => Err(Problem::failed("no shape ids are left on the page")),
        }
    }
}

