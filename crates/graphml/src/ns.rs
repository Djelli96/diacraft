//! The namespaces of a file, and which an element is in. A prefix means what the declarations in force at it say, whatever it is called.

use diacraft_container::xml::El;
use diacraft_sheetxml::ns::{MAX_PREFIXES_PER_ELEMENT, Scope, Vocabulary};
    fn of(uri: Option<&str>) -> Space {
    /// The elements inside this one, in order.
    /// The elements inside this one that hold a drawing's look.
    pub(crate) fn looks(&self) -> Result<Vec<At<'a>>, Error> {
        self.children().filter(|child| !child.as_ref().is_ok_and(|child| child.space != Space::Looks)).collect()
