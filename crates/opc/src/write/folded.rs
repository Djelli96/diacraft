
/// A folded part name, ordered as the reader's prefix check orders names: byte by byte with `/` before every other byte, so that a name is
/// followed by every name under it.
#[derive(Clone, PartialEq, Eq)]

impl Ord for Folded {
    fn cmp(&self, other: &Self) -> Ordering {
        slash_first(&self.0, &other.0)
    }
}

impl PartialOrd for Folded {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

