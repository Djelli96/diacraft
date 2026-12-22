    /// A mark of each `Name` of a shape of the chunk itself, sorted, and the facts of the chunks inside them that mark a name of their own. A mark that is not there says that no
    /// shape has the name; one that is there says only that one may, and the shapes are then read.
impl Facts {
    /// Whether a shape of the chunk, or inside one, may have the name marked `mark`.
        self.names.binary_search(&mark).is_ok() || self.inner.iter().any(|facts| facts.may_name(mark))
    }

    /// Whether a shape of the chunk, or inside one, has a name at all.
