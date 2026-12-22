/// The most the tree of a part can hold, whatever the part is, from what is known of it before it is parsed: `items` items at [`TREE_ITEM_BYTES`] each, and the
/// characters in its strings, which are at most the text the parse reads (`size.text_bytes`) and which a text that is made of many pieces holds at up to twice what
#[must_use]
pub fn tree_bound(items: u64, size: ParseSize) -> u64 {
    items.saturating_mul(TREE_ITEM_BYTES).saturating_add(size.text_bytes.saturating_mul(2))
}

