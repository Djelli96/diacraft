//! What the caller works out for a save, since this crate reads the cells of the model as they are: the types of the answers in [`WriteOptions`](super::WriteOptions).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// What the copy of a shape holds for the markup alone: the look that a style sheet of the drawing gives the shape by a link the file keeps. The markup says it for other programs, and DiaCraft's data
/// says that the shape holds none of it, so that the shape read again takes it from the style sheet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StyleLook {
    /// The cells of the sheet.
    pub cells: Vec<diacraft_doc::CellName>,
    /// The cells of the sheet that the shape holds as the word for the theme's value, as it holds them: the copy holds what each shows.
    pub themed: Vec<(diacraft_doc::CellName, diacraft_doc::Cell)>,
    /// The shape follows no such style sheet: the copy holds more in the rows of its text alone.
    pub words_alone: bool,
    /// The sections of the text's rows as the shape holds them, where the copy holds more; `None` where it holds the same.
    pub text: Option<Vec<Arc<diacraft_doc::Section>>>,
}

/// The figures and words groups draw themselves, by the `ID` of the page and of the group ([`WriteOptions::group_figures`](super::WriteOptions::group_figures)).
pub type GroupFigures = Arc<HashMap<(u32, u32), Arc<diacraft_doc::Shape>>>;

/// The shapes whose text is hidden, by the `ID` of the page and of the shape ([`WriteOptions::hidden_text`](super::WriteOptions::hidden_text)).
pub type HiddenText = Arc<HashSet<(u32, u32)>>;

/// The standard glue ids of the four first rows of a group, by the `ID` of the page and of the group ([`WriteOptions::group_sides`](super::WriteOptions::group_sides)).
pub type GroupSides = Arc<HashMap<(u32, u32), [u32; 4]>>;

/// The faces of the texts that name none themselves, by the `ID` of the page and of the shape ([`WriteOptions::text_faces`](super::WriteOptions::text_faces)).
pub type TextFaces = Arc<HashMap<(u32, u32), Arc<str>>>;

/// What the copies of shapes hold for the markup alone, by the `ID` of the page and of the shape ([`WriteOptions::style_looks`](super::WriteOptions::style_looks)).
pub type StyleLooks = Arc<HashMap<(u32, u32), StyleLook>>;
