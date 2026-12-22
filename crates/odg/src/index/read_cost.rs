
/// Bytes of memory the model costs for each item the reader counts: **the reader's own figure** (`read::ITEM_BYTES`, the bytes an item stands for).
/// It is the engine's hold of an open drawing in the process's ledger ([`ReadCost::model_bytes`]) and, twice over, the save's memory gate ([`ReadCost::save_bytes`]).
/// It was 54, the most a kind was measured at by the growth of the process's resident size (40 to 54), which misses a vector's room that nothing has touched.
/// memory tests hold a model to (its bytes, an eighth of them and 24 for each allocation), a connector needed 64.1 bytes an item and a common style
/// 63.9, and the kinds the reader charged too few items for more (a user-defined field 105, a package entry 95, an empty page 88, a paragraph with a span 79, a
/// kept hyperlink's wrapper 70) until the reader charged them what they keep (`read::cost::priced`): at 64 every kind measured is covered.

/// What the read that made a model cost, in the units a save's memory estimate is made of: a save holds the
/// caller's model while it reads the file again to compare it with, so it must know what the model weighs without reading the file to find
/// out. The reader sets it on the index it gives, and a save carries it to the index it gives. It is an estimate, in bytes of the memory a
/// read holds ([`ReadCost::model_bytes`] kept, [`ReadCost::transient_bytes`] while it reads), and no more than that.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadCost {
    /// Items the model holds ([`crate::ReadWork::items`]).
    pub items: u64,
    /// Bytes of pictures the model holds.
    pub media_bytes: u64,
    pub tree_nodes: u64,
    /// Bytes of the package the read inflated.
    pub inflated_bytes: u64,
    /// What the model the read made held when it was made, counted from the model itself ([`crate::figures`]): a save counts the model it is
    /// given the same way, and what it has grown by since is charged before the file is read again.
    pub figures: crate::figures::Figures,
}

impl ReadCost {
    /// What the model keeps: its items and its pictures.
    pub fn model_bytes(&self) -> u64 {
        self.items.saturating_mul(ITEM_BYTES).saturating_add(self.media_bytes)
    }

    /// What a read holds beside the model while it runs: the tree it parses and the parts it inflated.
    pub fn transient_bytes(&self) -> u64 {
        self.tree_nodes.saturating_mul(TREE_NODE_BYTES).saturating_add(self.inflated_bytes)
    }

    /// The peak of a save: the caller's model, the model of the file read again, and what that read holds beside it.
    pub fn save_bytes(&self) -> u64 {
        self.model_bytes().saturating_mul(2).saturating_add(self.transient_bytes())
    }
}

