#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementPath {
    /// Each step the element's name as the file writes it, prefix included, and its place where the name is shared.
    pub path: String,
    /// The same steps, each name by its namespace and the vocabulary of the specs, `(unlisted)` otherwise.
    pub label: String,
}

impl PartialEq<String> for ElementPath {
    /// An element path is its path as written, for a test that says which element it expects.
    fn eq(&self, other: &String) -> bool {
        self.path == *other
    }
}

impl PartialEq<&str> for ElementPath {
    fn eq(&self, other: &&str) -> bool {
        self.path == *other
    }
}

