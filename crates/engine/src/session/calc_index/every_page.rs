/// an edit of the document's sheet or of a style, which `sheet.set_cell` works out page by page. A pass over a page then does not go after the cells of other pages that name it, which
/// the pass over each of them works out where they stand. One inside another leaves the outer one in place.
pub(crate) struct EveryPage {
}

impl EveryPage {
    pub(crate) fn enter() -> EveryPage {
        EveryPage { entered: !EVERY_PAGE.replace(true) }
    }
}

impl Drop for EveryPage {
    fn drop(&mut self) {
        if self.entered {
            EVERY_PAGE.set(false);
        }
    }
