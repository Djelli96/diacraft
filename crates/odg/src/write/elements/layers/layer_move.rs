//! A `draw:layer` of an element of the file that a save may have to write, because the layer it names was renamed or removed.

/// The layer names of one shape of the file, or of a group's own figure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LayerMove {
    /// The ordinal of the element.
    pub ord: u32,
    /// The name the first layer of its list had, when its `LayerMember` is as it was read.
    pub read_first: Option<String>,
    /// The name it is written with when its `draw:layer` is written: that of its first layer now, or `layout`.
    pub now: String,
}
