
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Names;

impl Vocabulary for Names {
    fn reads(self, uri: Option<&str>) -> bool {
        Space::of(uri) == Space::Graphml
    }
}
