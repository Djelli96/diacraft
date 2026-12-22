use std::collections::HashSet;

use diacraft_opc::name::rels_part_name;
use diacraft_opc::xml::{self, El, Node, XmlLimits};

use super::WriteError;
use super::build::element;
use crate::VsdxError;

pub(super) const VIS: &str = "http://schemas.microsoft.com/visio/2010/relationships/"; // brand-ok: a URI the format defines
pub(super) const OD: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
pub(super) const PK: &str = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/";
pub(super) const NS_RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
pub(super) const NS_TYPES: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
pub(super) const CT_RELS: &str = "application/vnd.openxmlformats-package.relationships+xml";
pub(super) const CT_XML: &str = "application/xml";

pub(super) fn rel_type(base: &str, word: &str) -> String {
    format!("{base}{word}")
}
pub(super) struct Tree {
    pub(super) fn parse(name: &str, bytes: &[u8]) -> Result<Tree, WriteError> {
    pub(super) fn new(root: El) -> Tree {
    pub(super) fn bare(root: El) -> Tree {
    pub(super) fn drop_declaration(&mut self) {
    pub(super) fn bytes(&self, name: &str) -> Result<Vec<u8>, WriteError> {
pub(super) fn folder_of(part: &str) -> &str {
/// The rows of a relationships part as a tree.
pub(super) struct RelsTree {
pub(super) struct RelRow {
/// The `rId` numbers of a relationships part, walked up once however many ids are taken (see [`RelsTree::id_walk`]).
pub(super) struct IdWalk {
    used: HashSet<String>,
    n: u32,
    pub(super) fn next(&mut self) -> Option<String> {
    pub(super) fn empty(name: &str) -> RelsTree {
    pub(super) fn parse(name: &str, bytes: &[u8]) -> Result<RelsTree, WriteError> {
    pub(super) fn rows(&self) -> Vec<RelRow> {
    pub(super) fn next_id(&self) -> String {
    pub(super) fn next_ids(&self, count: usize) -> Vec<String> {
    pub(super) fn id_walk(&self) -> IdWalk {
    pub(super) fn add(&mut self, id: &str, ty: &str, target: &str) {
    pub(super) fn add_row(&mut self, row: &RelRow) {
        super::build::with_prefix(&mut row, self.tree.root.prefix().to_owned().as_str());
    pub(super) fn remove_ids(&mut self, ids: &HashSet<&str>) -> usize {
    pub(super) fn remove(&mut self, id: &str) -> bool {
/// The name of the relationships part of `source` (`/` for the package).
pub(super) fn rels_name(source: &str) -> String {
    rels_part_name(source)
}

#[cfg(test)]
mod tests {
    use super::*;
}
