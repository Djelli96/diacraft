//! Search for shapes: the words of a query found in the names and the search words of the masters of every stencil.
//!
//! What matches; the specification's, with the words of a query written out. A *word* is a run of letters and digits, and everything else parts words
//! (`Pump-House` is two). A master matches a query word when the word is **a whole word, in any case,** of the master's name or of its search words: `Air Cond` does not find
//! `Air Conditioner`, and `air` does. With **AND** (`all`, the default: Options, Advanced, Shape search, "All of the words") a master must have every word of the query, with
//! **OR** (`any`) one of them. The same word given twice is one word.
//!
//! **Where the words are read.** A stencil file's master has its **name** (`Name`, else `NameU`) and the text of the **`ShapeKeywords`** cell, read on the master's page sheet
//! (files put it there) and on the first few of its shapes' sheets, as a `V` or as the element's text. A built-in master has its name and the words of
//! [`super::keywords`] or of its family's table, and the names its aliases keep for it. A master of a stencil DiaCraft ships, made in code or bundled as a file, is searched
//! by the **subject words of its stencil** as well ([`super::subject_words`]): the words of the stencil it is listed under, so a master two stencils list has under each that
//! stencil's. A stencil file a person opened has none. A master that is hidden is not found (the Shapes window leaves it out too).
//!
//! **A stencil's name is not searched** (the owner's choice of 2026-12-10): a master is found by its own name and search words only. The built-in masters' names and words are in the
//! stencil index, and so are those of the masters of the bundled stencil files ([`super::bundled_rows`]), so a master of a stencil whose file is not loaded is found as well, and no
//! file is read or asked for.
//!
//! **Which stencils.** The built-in stencils (the ones a drawing has open first, in the window's order, then the others in the catalogue's: a stencil a template left closed
//! is a stencil DiaCraft ships, which a search finds), then the bundled stencils that are closed, in the order a listing offers them, and then the stencil files that are open (a
//! bundled one among them), in the order they were opened. That is the order they are **read** in, which decides which masters are read when the budget runs out; it is not the order
//! of the answer.
//!
//! **The answer's order** (to -4). One group for each stencil that holds a match. The groups of the open stencils come first, then those of the closed
//! ones, each in the order of the stencils' names, and the masters of a group in the order of theirs: in lower case, character by character, by code point ([`name_key`]), so that
//! a space and punctuation come before digits, digits before letters and a name that begins another before it. Of two stencils of one name in one group a stencil DiaCraft ships
//! comes first, then the stencil files in the order they were opened; two masters of one name keep the stencil's order.
//!
//! **Costs** (a hostile stencil: 100,000 masters, names and search words of megabytes). The query is at most [`MAX_QUERY_CHARS`] characters and [`MAX_QUERY_WORDS`] different
//! words of at most [`MAX_WORD_CHARS`]; a query past them is refused in words (a word dropped from an AND would find more, not fewer). The search looks at **at most
//! [`MAX_SEARCHED_MASTERS`] masters and reads at most [`MAX_SEARCHED_BYTES`] of names and search words**: each master is charged for the text it is read from **before it is read**,
//! a search word text past [`MAX_KEYWORD_BYTES`] is read to there and no further, and a search that meets either limit **stops and says so** (`complete` is false, and the
//! number of masters looked at is given), so a limit that is reached never lets more through. A word of a master is compared with the query's at most [`MAX_QUERY_WORDS`]
//! words, and **a master stops being read as soon as it is decided**, so the work is the bytes charged times 16 at the most, and nothing in it is quadratic in the stencil.
//! A match is held as a reference until the answer is in order (at most [`MAX_SEARCHED_MASTERS`] of them), and its entry is made only if it is listed. At most [`MAX_LISTED`]
//! masters are listed: **first the ones their own name and search words found, then the ones only their stencil's subject words found** (the owner's choice of 2026-12-10), each
//! kind in the order of the answer; `matches` counts them all.

use std::ops::ControlFlow;
use super::bundled_rows::{self, Bundled};
use super::opened::{MasterEntry, OpenedStencil, OpenedStencils};
use super::{MasterSpec, StencilSpec, catalogue, master_json_in, stencils_not_in, subject_words};
pub enum QueryProblem {
    pub fn words(self) -> String {
pub struct Query {
    words: Vec<String>,
    all: bool,
}

    pub fn parse(text: &str, all: bool) -> Result<Query, QueryProblem> {
    pub fn words(&self) -> &[String] {
    pub fn is_all(&self) -> bool {
    fn read(&self, text: &str, mask: &mut u32, tokens: &mut u64) -> bool {
    fn decided(&self, mask: u32) -> bool {
/// What is left of the budget of one search.
struct Budget {
    masters: usize,
    bytes: usize,
    stop: Option<Stop>,
}

impl Budget {
    fn new() -> Budget {
    fn charge(&mut self, bytes: usize) -> bool {
    /// The masters in `groups`: at most [`MAX_LISTED`].
pub(super) fn keyword_texts(master: &Master) -> Vec<&str> {
/// `text` cut to at most `most` bytes, at a character.
pub(super) fn cut(text: &str, most: usize) -> &str {
/// What the search counts as it goes.
struct Collector {
    matches: usize,
    searched: usize,
    tokens: u64,
    bytes: usize,
    keywords_cut: usize,
    budget: Budget,
    fn look(&mut self, query: &Query, name: &str, keywords: &[&str], subject: &str) -> Option<Option<By>> {
    fn hold<'a>(&mut self, held: &mut Vec<Held<'a>>, master: Entry<'a>, by: By) {
        self.matches += 1;
        held.push(Held { master, by });
    }
}

    fn name(&self) -> &str {
/// One stencil of the search.
enum Source<'a> {
    fn order_key(&self) -> (bool, String, bool, String) {
        match self {
            Source::Builtin(spec, open) => (!*open, name_key(spec.name), false, name_key(&super::title_in_list(spec))),
    fn group(&self, masters: Vec<Value>) -> Group {
        match self {
            Source::Builtin(spec, open) => Group { id: spec.id.to_owned(), name: super::title_in_list(spec), builtin: true, open: *open, masters },
    sources.extend(open.iter().filter_map(|id| super::builtin_stencil(id)).map(|s| Source::Builtin(s, true)));
pub fn search(opened: &OpenedStencils, query: &Query) -> Outcome {
    for m in spec.listed().inspect(|_| super::work::examined()).filter(|m| !m.is_hidden()) {
pub fn answer(text: &str, query: &Query, outcome: &Outcome) -> Value {
#[path = "search_tests.rs"]
mod tests;
