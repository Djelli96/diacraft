}

impl Named {
    /// The shapes with `ids` on page `page`, in one walk of it.
    pub(crate) fn of(doc: &Document, page: u32, ids: impl IntoIterator<Item = u32>) -> Result<Named, Problem> {
        let wanted: HashSet<u32> = ids.into_iter().collect();
        Ok(Named { page, found: find_named(doc, page, &wanted)? })
    }

    /// Where the shape with `id` is (the first in document order, as `Document::find_shape` gives it), if it is on the page.
    pub(crate) fn get(&self, id: u32) -> Option<&ShapeRef> {
        self.found.get(&id)
    }

    /// Where the shape with `id` is, or why there is none, in the words of `require_shape`.
    pub(crate) fn require(&self, id: u32) -> Result<ShapeRef, Problem> {
        self.found.get(&id).cloned().ok_or_else(|| Problem::bad(format!("page {} has no shape {id}", self.page)))
    }
}

