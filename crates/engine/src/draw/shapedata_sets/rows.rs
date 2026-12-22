use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_doc::ShapeDataSet;

use super::super::shapedata::{Field, MAX_NAME_CHARS, MAX_TEXT_CHARS, free_name, name_of, writable};
use super::{clean, field_of};
/// A field of a set, as it goes on a shape.
pub(super) struct Given {
    /// The set's name.
    pub(super) set: String,
    /// The field's row name in the set.
    pub(super) row: String,
    /// The name of the row it makes on a shape: the set's when a formula can use it, else one made of it or of the label.
    pub(super) name: String,
    /// The label it has on a shape: the set's, or the name for a field with none.
    pub(super) label: String,
    pub(super) field: Field,
    pub(super) fn row_names(&self, record: &Record) -> Vec<String> {
    fn is_labelled(&self, field: &Field) -> bool {
pub(super) fn given_by(set: &ShapeDataSet) -> Vec<Given> {
/// The fields of a shape, found by their row names in any case.
pub(super) struct Held<'f> {
    by_name: HashMap<String, &'f Field>,
}

impl<'f> Held<'f> {
    pub(super) fn of(fields: &'f [Field]) -> Held<'f> {
    pub(super) fn home(&self, record: &Record, given: &Given) -> Option<&'f Field> {
/// Where the fields that are applied to a shape go.
pub(super) struct Places {
    /// The shape's row each field goes to, in the order of the fields: `None` until it is given a new one.
    pub(super) of: Vec<Option<String>>,
    /// For each row of the shape that is written over, the place in the list of the field whose cells it takes.
    pub(super) over: HashMap<String, usize>,
}

impl Places {
    fn put(&mut self, n: usize, field: &Field) {
pub(super) fn name_new(given: &[Given], of: &mut [Option<String>], taken: &mut HashSet<String>) -> Vec<(usize, String)> {
