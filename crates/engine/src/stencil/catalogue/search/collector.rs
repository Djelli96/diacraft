/// The most bytes of one search-words cell that are read; the rest of it is not looked at.
pub const MAX_KEYWORD_BYTES: usize = 4_096;
}

impl Collector {
    /// Reads one master: `name` and its own search words `keywords`, and then, if those do not decide, the subject words of its stencil → whether it matches, and by what.
    /// Charged first; `None` when the budget is out (nothing was read).
        let (bytes, was_cut) = bytes_of(name, keywords);
        // A stencil's subject words are DiaCraft's own and short: they are never cut.
        let bytes = bytes.saturating_add(subject.len());
        if !self.budget.charge(bytes) {
            return None;
        }
        self.searched += 1;
        self.bytes = self.bytes.saturating_add(bytes);
        self.keywords_cut += usize::from(was_cut);
        let mut mask = 0_u32;
        let mut decided = query.read(name, &mut mask, &mut self.tokens);
        for k in keywords {
            if decided {
                break;
            }
            decided = query.read(cut(k, MAX_KEYWORD_BYTES), &mut mask, &mut self.tokens);
        }
        if query.decided(mask) {
            return Some(Some(By::OwnWords));
        }
        query.read(subject, &mut mask, &mut self.tokens);
        Some(query.decided(mask).then_some(By::SubjectWords))
    }

    /// Counts a match and holds it, to be put in order and listed when the whole search is done.
    if text.len() <= most {
        return text;
    }
    text.get(..text.floor_char_boundary(most)).unwrap_or("")
}

/// The bytes the search would read of a master with this name and these search words, and whether any search words were cut.
fn bytes_of(name: &str, keywords: &[&str]) -> (usize, bool) {
    let mut bytes = name.len();
    let mut was_cut = false;
    for k in keywords {
        bytes = bytes.saturating_add(k.len().min(MAX_KEYWORD_BYTES));
        was_cut |= k.len() > MAX_KEYWORD_BYTES;
    }
    (bytes, was_cut)
}

