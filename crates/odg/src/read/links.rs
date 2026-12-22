//! Tier 3, a stale link to a master (the design's "A stale master link").
//!
//! An instance of a master holds only what differs from the master (design decision 7), and the rest is inherited: its geometry, its shape data (the `Prop` rows)
//! and its user rows (the `User` rows). When another program edits the outline the master gave the shape, **the link is stale** (`ext::tier3::judge` takes it
//! out: the shape's native outline is what it is now, and it is no longer the master's). The data was never in the markup, so a shape that only dropped the link
//! would lose it. **A stale link keeps the shape's own copies of the inherited shape data and user rows**: for each row of the master's counterpart of the shape
//! (`Prop` and `User`) that the shape does not hold itself, the shape gets a copy, and the shape's own rows stay as they are. Shape data and user cells are
//! never lost.
//!
//! **Where the master is.** The master's body is in DiaCraft's document file, which a LibreOffice save drops: then there is no master to copy
//! from and the shape keeps what it holds (the spec question of the report: where the copies come from after such a save).
//!
//! **The work.** One walk of each page that has a stale link (charged by the shapes it visits), the shapes found by an index of the links by `ID`, the masters by
//! an index made once, and each master's shapes by a map of their `ID`s made once for a master a member link asks about.
use super::Reader;
pub(super) fn keep_copies(r: &mut Reader, doc: &mut Document, index: &ShapeIndex) -> Result<(), OdgError> {
mod tests {
    /// **Of the review.** The walk of a page for the shapes that went stale is one visit for each shape of the page, charged: the plain shapes beside the stale one cost
    /// **Of the review.** The copies are put into a section the shape does not hold only while the shape has room for one more section; past the cap of a sheet the
}
