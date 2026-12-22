
/// The vocabulary a reader of the codec's parts reads: the codec's namespace and no other.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Ours;

impl Vocabulary for Ours {
    fn reads(self, uri: Option<&str>) -> bool {
        uri == Some(URN)
    }
}

