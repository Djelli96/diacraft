//! A drawing that came from a `.diacraft` file, and the save of one: what the engine keeps of it, the content stamp and the open.
//!
//! **The format is `docs/diacraft-format.md`**, and the package is `diacraft_native`. The engine's part is to keep what a later save needs and to hand
//! it over:
//!
//! * [`NativeState`], kept by the [`OpenFile`](crate::file::OpenFile) beside the file's bytes: the kind of the file and what the next write copies from the package as it was read or
//!   written (`diacraft_native::Decoded`: the very `Arc` of each page and master, the entries that held them, and the blobs). **A save that changed nothing writes the file it read**, and one
//!   that changed a page rewrites that page's part only. Cloning it copies a pointer: the session clones its state for every command.
//! * [`open`]: the open: the memory the read may use is what the process leaves of the budget, held for it by a reservation while it runs and never more
//!   than `open::READ_BUDGET`, the smaller of the process's budget and the package's own; the package is read by `diacraft_native::read`, the themes are
//!   derived from their bytes (the codec stores no derived data: `odgfile::read_themes`, the one way a theme's colours and fonts are read), and the refusals are in words.
//! * [`save`]: the save: the identifier ledger the session keeps, the content stamp, the picture of the first page, and the writer, held to the memory the process leaves.
//!
//! **The content stamp** (the design's 4.4): the fingerprint of the model's canonical encoding as it was when the drawing was read from a foreign file. A model writer (the VSDX one, from
//!) writes the bookkeeping the foreign file had while the content's stamp is still it, and the bookkeeping of an edited save otherwise. The decision is
//! [`content_unchanged`]: **it compares fingerprints and never asks the dirty flag**, which does not survive a reopen (a drawing edited after it was read from a VSDX file and saved as
//! `.diacraft` is clean in the session that opens that, and its content is not what the VSDX file held).
//!
//! **The stamp is made when it is needed, not at the open and not at a save** (the pass was a third of the open's time, and a save of a VSDX file that nothing asks the stamp of
//! would pay for it). A named VSDX file arms it as *pending* ([`ContentStamp`](crate::file::ContentStamp)), which **keeps the document the drawing was read as** (a clone of the `Arc` taken
//! at the open: no pass, no copy; the session counts it with the documents it holds). The first thing that needs the stamp makes it, once, **from that document**, and lets go of it: a Save
//! As to `.diacraft`, or the decision of a model writer once the drawing is not that document (`Session::content_unchanged`). No save fingerprints, and the baseline a save replaces is no
//! longer the thing the stamp depends on. While it is pending, the drawing is unchanged when it is the very document the stamp keeps, and no pass is made ([`stamp_of`], one pass over the
//! model's encoding, one part at a time, only when it fits beside what the process holds at that moment: otherwise there is none, which reads as edited). **A `.diacraft` file keeps its
//! stamp in `state.xml`, and a save carries it: it is never taken again.**

pub(crate) mod open;
pub(crate) mod save;

use std::sync::Arc;

pub use diacraft_native::{Kind, Limits, sniff};
pub(crate) use open::read_stencil;
pub use open::{Read, read_native};

    pub fn kind(&self) -> Kind {
    pub fn extension(&self) -> &'static str {
pub fn kind_of_extension(extension: &str) -> Option<Kind> {
pub fn extension_note(kind: Kind, extension: &str) -> Option<String> {
/// The content stamp of `doc`, and what it cost, **when a pass fits beside `held` bytes** the process holds and the codec takes the model within the budget of an open; `None` otherwise (a
/// drawing the codec cannot encode has no stamp, and is not refused for it: its open does not depend on the stamp).
    pub fn with(self, cost: StampCost) -> StampWork {
mod tests {
}
