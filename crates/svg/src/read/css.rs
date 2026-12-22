//! The style sheets of a drawing: `style` elements and `style` attributes, and which declarations reach an element.
//!
//! **Copied and changed from `storytold/vectorcraft` (MIT or Apache-2.0), commit `690864d4`, `crates/svg/src/import/css.rs`**: the split of
//! declarations at the semicolons outside quotes and brackets, the removal of comments, the walk of rules and at-rules, the selector parser
//! for types, classes, ids and attributes with descendant and child combinators, the memoised match and the index of rules by the compound
//! on the right. Changed here: no `:not()`, the interaction states select nothing, every selector the engine does not support is reported
//! and not silently dropped, every match is charged to a budget, and the rules count against a cap (`docs/provenance.md`).
//!
//! Precedence: `!important`, then the `style` attribute, then the selector's specificity, then the order in the sheet. A presentation
//! attribute applies only when no declaration sets the property.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_container::xml::{El, Node};

use super::error::ReadError;
pub(super) struct Declaration {
pub(super) fn declarations(s: &str) -> Result<Vec<Declaration>, ReadError> {
struct Compound {
    tag: Option<String>,
    ids: Vec<String>,
    classes: Vec<String>,
    attrs: Vec<(String, Option<String>)>,
    /// `:root`: only the outermost element.
    root: bool,
    /// An interaction state (`:hover`): nothing at rest has it.
    never: bool,
}

impl Compound {
    fn matches(&self, el: &El, is_root: bool) -> bool {
    fn cost(&self, el: &El) -> u64 {
struct Selector {
    parts: Vec<(Compound, bool)>,
    /// (ids, classes and attributes and states, types).
    specificity: (u32, u32, u32),
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '-' || c == '_'
}

type Chars<'a> = std::iter::Peekable<std::str::Chars<'a>>;
    fn parse(s: &str) -> Option<Selector> {
    fn matches(&self, path: &[&El], work: &mut Budget) -> Result<bool, ReadError> {
pub(super) struct Budget {
    pub(super) used: u64,
    pub(super) fn new(max: u64) -> Budget {
    pub(super) fn bytes(max: u64) -> Budget {
    pub(super) fn take(&mut self, n: u64) -> Result<(), ReadError> {
pub(super) struct Sheet {
    pub(super) unsupported_selector: bool,
    /// A sheet imports another.
    pub(super) imports: bool,
    /// A rule applies only sometimes (`@media`, `@supports`).
    pub(super) conditional: bool,
}
    pub(super) fn add(&mut self, css: &str) -> Result<(), ReadError> {
    pub(super) fn declared<'s>(&'s self, path: &[&El], inline: &'s [Declaration], work: &mut Budget) -> Result<HashMap<&'s str, &'s str>, ReadError> {
/// The text of a `style` element, when it holds CSS.
pub(super) fn sheet_text(el: &El) -> Option<String> {
    if el.attr("type").is_some_and(|t| !t.trim().is_empty() && !t.trim().eq_ignore_ascii_case("text/css")) {
        return None;
    }
    Some(
        el.children
            .iter()
            .filter_map(|n| match n {
                Node::Text(t) | Node::CData(t) => Some(t.as_str()),
                _ => None,
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests;
