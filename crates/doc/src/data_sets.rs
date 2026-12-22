//! **A data set is a snapshot stored in the drawing**: its columns, its rows, the key that tells the rows apart across refreshes, the links that join a row to shapes, the settings and the
//! shapes in conflict. The link runs one way, from the file to the drawing. A drawing shows its data sets with the source file absent.
//!
//! **Ids are never given again**. A drawing keeps the id its next data set takes ([`DataSets::next_id`], the file's `NextID`) and a data set keeps the id its next row takes
//! ([`DataSet::next_row_id`], `NextRowID`); removing a data set or a row moves neither back.
//!
//! **The model.** [`DataSets`] holds each [`DataSet`] behind an `Arc`, and a data set's rows are a persistent list ([`SharedVec`]) behind their own `Arc`s, so that a clone of a document (an undo
//! step) takes a count and an edit of one setting copies no row. The links are a map from the shape to its row, so that a shape links to at most one row of a data set by the shape of the type.
//!
//! **Window state** ([`WindowState`]) is the tab order, the tab in front and each data set's sort. It is view state: the commands change it as no undo step.
//!
//! **What a file keeps**: a data set read from a `.vsdx` file also holds what the file says that no field of the model does ([`FileRecord`], and [`SetsRecord`] for the list), so that a
//! save writes it back as it was. A data set that DiaCraft cannot read in full is read only ([`ReadOnly`]).
//!
//! **Caps**: [`MAX_DATA_SETS`] data sets in a drawing, [`MAX_DATA_COLUMNS`] columns and [`MAX_DATA_ROWS`] rows in a data set, [`MAX_ROW_LINKS`] shapes linked to a row, and
//! [`MAX_SHAPES_PER_DATA_COMMAND`] shapes in one command. They hold at each door: [`DataSets::add`] is the import's, [`DataSet::new`] and [`DataSets::from_parts`] are a file reader's.

mod markup;
pub use markup::{DataRecord, RecordMarkup};

use crate::raw::{Passthrough, RawAttrs};
use crate::shared::SharedVec;
use crate::{TextProblem, check_text, page_name_key};
/// `Options` bit: the data set is not listed in Refresh Data.
pub const OPTION_NOT_IN_REFRESH_LIST: u32 = 2;
/// `Options` bit: the query waits for the next refresh.
pub const OPTION_QUERY_DEFERRED: u32 = 8;
    fn set_language(&mut self, tag: Option<&str>) {
/// A key column's value as keys compare it (project rule until census ask 3 reads the reference): text with case, numbers as numbers.
/// A row taken out of a data set, and the shapes `(page, shape)` that were linked to it.
pub type RemovedRow = (Arc<Row>, Vec<(u32, u32)>);

    id: u32,
    name: Arc<str>,
    rows: SharedVec<Arc<Row>>,
    links: Arc<BTreeMap<(u32, u32), u32>>,
    conflicts: Arc<Vec<Conflict>>,
    settings: Settings,
    read_only: Option<ReadOnly>,
    file: Option<Arc<FileRecord>>,
}
    /// headings repeat give a shape two fields). The shapes linked already keep their rows: a field is found by its label too.
    fn names(&self, named: impl Fn(u32, u32) -> bool) -> bool {
/// At least one column, at most the cap, identities and field names there and each once.
    /// its left when it was the last.
            let order = self.tab_order();
                any |= set.link(row, to, shape).is_ok();
