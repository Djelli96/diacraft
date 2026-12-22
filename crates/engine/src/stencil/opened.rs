//! Stencils opened from files: what a session keeps of one, and what it answers about it.
//!
//! An opened stencil is a list of its masters worked out once, when it is opened (each master's name, its size, whether it is one-dimensional,
//! how many places a connector can join, and its icon, looked at and not decoded: `icon.rs`), and what its masters are had from, never changed:
//!
//! * for a `.vssx` or `.vssm`, the document the file reads as (`diacraft_vsdx::read`), kept whole behind an `Arc`;
//! * for a `.diacraft-stencil` (a person's file, and the stencils the program holds as files), **the file's own bytes, compressed**
//!   ([`diacraft_native::LazyPackage`]): its document part, and a master's part inflated and parsed when a drop, a tile or its icon asks
//!   for it, the last used kept. The open reads each master once, one at a time, for the listing and the words a search and a lookup need, and
//!   keeps those and no model of it.
//!
//! Nothing is drawn from a stencil and nothing in it runs: a stencil that allows macros is read like the rest, and its project is not a part the
//! reader takes.
//!
//! **Costs.** The work of opening is the reader's, which is bounded by its limits, and then one pass over the masters, each with a handful
//! of cell reads and a pass over its own icon text if that is short enough to be an icon. A listing holds at most [`MAX_LISTED_MASTERS`]
//! masters of a stencil; the masters past it are still there to drop, by their `ID` or their name.

use std::borrow::Cow;
use super::bring::{Identity, guid_key};
use super::bundled_rows::{self, Bundled};
use super::icon::{self, IconInfo, IconProblem};
use super::search;
use crate::text::shown;
/// What the opened stencils together may hold of what the reader limits for one file (`diacraft_vsdx::Limits`): its 512 MiB of XML parsed, 12
/// million items kept and 512 MiB of pictures (20 million and 1 GiB before; 12 million items are some 2.4 GB of model and trees at their dearest). **A file's size says nothing of its model**: a file of a few hundred kilobytes may inflate to its
    /// sums above are caps of what the stencils may hold of one file's limits; this is what they hold of the memory** (the items were summed, and a model is
pub const MAX_LISTED_MASTERS: usize = 2_048;
pub enum IconState {
    pub position: usize,
    pub name: String,
    /// The shape's size in inches: for a master of one shape, its `Width` and `Height`; of several, the box that holds them.
    pub width: f64,
    pub height: f64,
    pub connection_points: usize,
    pub one_d: bool,
    pub hidden: bool,
    /// How many shapes the master holds at its top level (a drop takes one).
    pub top_shapes: usize,
    pub icon: IconState,
    pub part: bool,
}

impl MasterEntry {
    pub(super) fn to_json(&self) -> Value {
    id: String,
    /// What the window and the listings call it: the title the file gives itself ([`OpenedStencil::titled`]), else the file's name.
    name: String,
    bundled: Option<&'static Bundled>,
    /// What its model took of the reader's limits, charged against [`MAX_OPEN_XML_BYTES`] and the others.
    cost: ModelCost,
    entries: Vec<MasterEntry>,
    by_id: HashMap<u32, usize>,
    /// Masters whose `ID` an earlier master has: not addressable, and not listed.
    ignored: usize,
    /// How many masters of the model have each `UniqueID`, and each `BaseID` (as [`guid_key`] makes them), for the master matching.
    unique_counts: HashMap<String, u32>,
    base_counts: HashMap<String, u32>,
pub struct Listing {
}

        }
    }
}
        let res = Resolver::new(&one);
    pub name: Option<String>,
    pub canonical: Option<PathBuf>,
    pub file_bytes: u64,
    pub stamp: Option<FileStamp>,
    /// The memory the stencil takes beyond what the session holds of its document.
    pub memory_bytes: u64,
}

        stencil.file_name = self.file_name.clone();
    pub fn source(&self, entry: &MasterEntry) -> Result<(Cow<'_, Document>, usize), String> {
    fn facts(&self, entry: &MasterEntry) -> Option<&Facts> {
    pub fn bundled(&self) -> Option<&'static Bundled> {
    pub fn name(&self) -> &str {
    pub fn titled(mut self, title: Option<String>) -> OpenedStencil {
    pub(super) fn place(&self) -> Option<&std::path::Path> {
    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    pub fn file_bytes(&self) -> u64 {
    pub fn identity(&self, entry: &MasterEntry) -> Identity {
    pub fn icon_text(&self, entry: &MasterEntry) -> Option<String> {
    if top_shapes == 1 && !live.is_empty() {
        let first = live.first().copied().unwrap_or(0);
        let sheet = at(first);
    super::default_open_ids()
}
    items: Vec<Arc<OpenedStencil>>,
    next: u32,
    /// The number the last new stencil's title has (Stencil1, Stencil2, ...). A title is not given again in a session.
    titled: u32,
    row: &'static str,
    /// The stencils listed before it: it is opened after the last of them that is open then, and first when none is.
    before: Vec<&'static str>,
    /// What the open of the drawing said of it in its warnings, which stops being true once it is open.
    note: Option<String>,
    pub fn open_builtin(&mut self, id: &str) -> Option<bool> {
        let id = super::find_stencil(id)?.id;
    /// has not been read ([`OpenedStencils::add_bundled`]). A bundled stencil that is not among `ids` is closed.
    pub fn set_builtins(&mut self, ids: &[&str]) {
        let mut next: Vec<&'static str> = Vec::with_capacity(ids.len().min(super::stencils().len() + bundled_rows::rows().len()));
        for id in ids {
            let found = super::find_stencil(id)
    pub fn reset_builtins(&mut self) {
    /// Opens the stencil of the program's own table that `stencil` is (`OpenedStencil::into_bundled`), at the end of the built-in stencils; one that is open stays as it was.
    pub(crate) fn add_bundled(&mut self, stencil: OpenedStencil) -> Arc<OpenedStencil> {
        let Some(row) = stencil.bundled else { return self.add(stencil) };
        if let Some(open) = self.bundled_open(row.id) {
            return Arc::clone(open);
        }
        self.list_bundled(row.id);
        self.add(stencil)
    }

    /// Adds a stencil (its id came from [`OpenedStencils::next_id`]).
    pub fn add(&mut self, stencil: OpenedStencil) -> Arc<OpenedStencil> {
    pub fn close(&mut self, id: &str) -> bool {
    pub fn close_builtin(&mut self, id: &str) -> bool {
#[cfg(test)]
mod tests;
