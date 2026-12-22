use std::cell::Cell;

thread_local! {
    static NAME_COMPARISONS: Cell<u64> = const { Cell::new(0) };
    static NAME_BYTES: Cell<u64> = const { Cell::new(0) };
}

/// Starts every count over.
pub fn reset() {
    NAME_COMPARISONS.with(|c| c.set(0));
    NAME_BYTES.with(|c| c.set(0));
}

/// The comparisons of two part names made by the check that no name is the prefix of another: the reader's sort, and the writer's
/// search for the neighbours of a name.
#[must_use]
pub fn name_comparisons() -> u64 {
    NAME_COMPARISONS.with(Cell::get)
}

/// The bytes of part names that check looked at, in its comparisons and in the walk that follows them.
#[must_use]
pub fn name_bytes() -> u64 {
    NAME_BYTES.with(Cell::get)
}

pub(crate) fn name_comparison(bytes: usize) {
    NAME_COMPARISONS.with(|c| c.set(c.get().saturating_add(1)));
    name_bytes_looked_at(bytes);
}

pub(crate) fn name_bytes_looked_at(bytes: usize) {
    NAME_BYTES.with(|c| c.set(c.get().saturating_add(bytes as u64)));
}
