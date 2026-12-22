//! **A price is the bytes the allocator hands out for an object, and never less.** An allocation of `n` bytes is a chunk of `n` and eight more, rounded up to
//! sixteen and never under thirty-two ([`chunk`], glibc's); an `Arc<str>` is its two counts and its bytes ([`arc_str`]); a list that grows by pushes holds room
//! for four at the first and twice as much each time it is full ([`push_bytes`]), and a list made whole from a sized source holds what it has. The sizes of the
//! model's types are read from the types ([`std::mem::size_of`]), so a field the model gains raises the price with it and no figure here is a guess that a change
//! of the model leaves behind. What cannot be read from a type is measured, and each measure is held by `crates/vsdx/tests/it/memory_price.rs` (the bytes charged
//! against the growth of a process in which the read was made, one kind of file in a process of its own).
//!
//! **A string and a buffer are priced at what the memory tests hold an allocation to** ([`block`]): the bytes asked for and 24 more, the most
//! glibc adds to one, where [`chunk`] is what glibc adds to that one request (8 to 23). `crates/vsdx/tests/it/memory_counted.rs` counts what a read keeps, byte by
//! byte and allocation by allocation, and holds the charge to the count with 24 bytes for each allocation (the law, which no allocator's own
//! rounding is under: it is the bound and not glibc's figure). A model made of many small allocations (the names and values of a kept tree, the strings of a held
//! row, a connect's two cell names) was priced at glibc's chunk to the byte, and the margin of an eighth on it was a few bytes an allocation: a connect was charged
//! 234 bytes where the law asks 240, a kept element of an attribute and a child 558 where it asks 616. **Text is so charged at more than nine eighths of its length**
//! The margin of an eighth is on a price that holds the text, so a kind made mostly of long text (a formula of 10 KiB, a text of 64 KiB, a
//! kept text of 1 MiB) meets the law without a change here, where the whole-model codec charged text by its length and fell short of it.
//!
//! **A map of cells is priced at its worst.** The standard library's `BTreeMap` makes its first leaf at the first entry, a leaf of eleven slots (1,160 bytes asked for), and a map
//! built one insertion at a time in an order a file chooses has leaves between five and eleven entries full ([`cells_map_bytes`]): the price of a place of `n` cells is the bytes of the
//! nodes it has at five a leaf, so that a place the file orders against the map costs no more than it was charged. **A node is priced so that its charge is the figure the engine's count
//! gives it** ([`CELLS_LEAF_PRICE`], [`CELLS_INNER_PRICE`]: the law's 1,344 and 1,440 bytes, with the margin), and **a cell in the first leaf is charged at least the figure the engine's
//! count gives it besides its node** ([`cell_floor`]): the charge of a drawing is held by the ledger for as long as it is open, and the engine's edits grow the count it is held to
//! (a page of shapes of eight cells was charged 6 to 7 percent under that count, which a drawing of about 129 such shapes already shows).

/// allocation a read keeps (`crates/vsdx/tests/it/memory_counted.rs`, the law): a price of `chunk` is under it by 16 for most `n`, which an
pub const fn formula_node_bytes() -> u64 {
pub const CELLS_LEAF_SLOTS: usize = 11;

/// What a cell is priced at least, besides the node that holds it, when its place holds fewer than [`CELLS_LEAF_SLOTS`] before it: **what the engine's count gives it**, the figure of
/// first ([`vec_bytes`]), which a charge is not under (an element that held one child and an element that held one in it was charged 128 bytes under the count for each).
pub fn kept_other_bytes(have: usize, node: &Node) -> u64 {
pub fn kept_element_bytes(have: usize, el: &El) -> u64 {
mod tests {
}

#[cfg(kani)]
mod kani_k8;
