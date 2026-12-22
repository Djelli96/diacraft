
/// The most parts a document holds in [`crate::Document::parts`]: 50,000, the package cap on entries. A project rule (the native format's global
/// constraints); checked at the door by [`crate::Document::check_limits`].
pub const MAX_PARTS: usize = 50_000;

/// Attributes and child nodes the model has no field for: the pair [`RawAttrs`] and [`Passthrough`] that `raw` and `passthrough` fields hold, kept together
/// under one tag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    /// The attributes, in file order.
    pub raw: RawAttrs,
    /// The child nodes, each at its place among its siblings.
    pub kept: Passthrough,
}

/// One relationship of the package: where it comes from, its ID, type, target and whether the target is outside the package. Filled by the VSDX reader
/// (a package's and its parts' relationships) and the `.odg` reader (a manifest's rows), written back by the writer of the same format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rel {
    /// The part the relationship comes from (the package itself is `/`).
    pub source: Arc<str>,
    /// Its ID (`rId1`), compared ASCII case-insensitively as OPC compares them.
    pub id: Arc<str>,
    /// Its type (a URI), verbatim.
    pub kind: Arc<str>,
    /// Its target, verbatim.
    pub target: Arc<str>,
    /// `TargetMode="External"`.
    pub external: bool,
}

