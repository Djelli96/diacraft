
/// The kinds as they were last read.
#[derive(Debug, Default)]
pub(crate) struct KindsCache {
/// The drawing's generation and revision and the editing languages the kinds were read for.
type KindsKey = (u64, u64, Vec<Tag>);

impl KindsCache {
    /// The kinds read last, for a part of the window that cannot read them itself.
    pub(crate) fn kinds(&self) -> Kinds {
        self.kinds
    }
}

