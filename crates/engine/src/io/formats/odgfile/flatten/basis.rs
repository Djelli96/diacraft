//! What says which shapes of a drawing are the file's, and so are not flattened.

use super::PageBasis;
use diacraft_doc::Shape;
use diacraft_odg::ShapeIndex;

/// What says which shapes of a drawing are the file's, and so are not flattened.
#[derive(Clone, Copy)]
pub(crate) enum Basis<'a> {
    /// **The file the drawing stands on** (a save into an `.odg`): the index maps the shapes of the file, and every other shape is new. The flag says the file is a flat one (`.fodg`), which has no
    /// document file of DiaCraft's to carry a page cell no attribute holds.
    File(&'a ShapeIndex, bool),
    /// **No file** (a save from the model alone, `diacraft_odg::write_with(doc, None, ..)`): every shape is new to the package that is made, so the file's own are told by
    /// what they hold. **A shape that holds ODF data is in the form a file gives** (it was read from an `.odg`, directly or through a `.diacraft` file: explicit geometry, constants, and
    /// the held names, values and units the writer writes back while their stamps hold), and is left as it is but for the colours a person chose; a shape that holds none was made by
    /// the engine, and is flattened as a new shape of a file is.
    Model,
}

impl<'a> Basis<'a> {
    /// What the basis says of the page at `at`: `None` for a page the file's index does not hold (the page is left as it is).
    pub(super) fn of_page(self, at: usize) -> Option<PageBasis<'a>> {
        match self {
            Basis::File(index, _) => index.page(at).map(PageBasis::Index),
            Basis::Model => Some(PageBasis::Model),
        }
    }
}

impl PageBasis<'_> {
    /// Whether a delete left `shape`, which the file holds as a group that draws a figure of its own, with its deleted-member markers alone. The writer then writes one element
    /// in the group's place, which is to draw that figure, and the model holds the figure on the master: the shape is flattened as a new one.
    pub(super) fn left_bare(&self, shape: &Shape) -> bool {
        let PageBasis::Index(page) = self else { return false };
        !shape.children.is_empty()
            && !shape.has_members()
            && page.ordinal(shape.id).is_some_and(|group| page.faces().iter().any(|&(_, of)| of == group))
    }

    /// Whether `shape` is the file's and is left as the file has it: it is held, and not [`left_bare`](Self::left_bare).
    pub(super) fn as_it_is(&self, shape: &Shape) -> bool {
        self.holds(shape) && !self.left_bare(shape)
    }
}
