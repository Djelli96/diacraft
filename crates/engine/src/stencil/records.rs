use super::dress::{FieldDef, FieldKind, More};
use super::family::Member;
use super::meta::{Size, Sizes};
use super::store::BASIC_SET;
use super::{MasterSpec, Outline, StencilSpec, index, shipped_stencils, tree};
pub(super) fn stencils() -> Option<&'static [StencilSpec]> {
pub(super) fn observed(us: Option<index::Size>, metric: Option<index::Size>) -> Option<Sizes> {
pub(super) fn page_data(record: &'static index::Master) -> &'static [FieldDef] {
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

}
