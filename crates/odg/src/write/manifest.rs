use diacraft_container::xml_scan::{AttrSpan, Tag, TagKind, is_blank, scan_tags_with, tag_attributes};

use super::splice::{Splicer, escape_value};
use super::{WriteError, WriteWork};
use crate::limits::Limits;

/// The manifest's namespace.
const MANIFEST_URI: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
/// The row being read: its path, where its unit starts, how it is written and where its media type is.
struct OpenRow {
struct Scan<'a> {
    bytes: &'a [u8],
    rows: Vec<Row>,
    style: Option<Style>,
    root_close: usize,
    root_row: Option<usize>,
    /// Each prefix in force, to the URIs bound to it, the innermost last, and how many each open element declared.
    bound: HashMap<String, Vec<String>>,
    declared: Vec<Vec<String>>,
    open_row: Option<OpenRow>,
    spans: Vec<AttrSpan>,
    fn visit(&mut self, tag: &Tag<'_>) {
mod tests {
    use super::*;

    const URI: &str = MANIFEST_URI;

    fn scanned<'a>(bytes: &'a [u8], work: &mut WriteWork) -> Manifest<'a> {
    fn edited(bytes: &[u8], remove: &[&str], add: &[(&str, &str)]) -> String {
    fn plain() -> String {
    #[test]
}
