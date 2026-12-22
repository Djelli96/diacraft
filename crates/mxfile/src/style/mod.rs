//! Style strings (S-R1 to S-R9, S-R17 to S-R23): the one `style` attribute of a cell, read into a typed [`Style`] of the keys the
//! importer reads, resolved against the stylesheet's defaults and named styles.
//!
//! * [`grammar`] splits a string into pieces in one pass (S-R1). [`defaults`] is what a shape and a connector have before their own style (S-R7), and [`named`] is the named styles
//!   (S-R8). [`keys`] is the list of keys the importer reads, how each value is read (S-R5, with the built-in values of S-R9) and the two names that stand for text: `def(n)` and
//!   `stencil(...)`. [`colour`] reads colours and colour keywords (S-R17), with the CSS names of `diacraft-color`.
//! * [`StyleCache::resolve`] gives the [`Style`] of a cell: the defaults of its [`CellKind`] (unless the string starts with `;`), then the pieces left to right, a named style's keys
//!   copied in at its place, a value of `none` taking its key away (S-R4). **Each distinct style text is parsed once** and shared, however many cells use it, and every loop charges its
//!   units (bytes of style text hashed and walked, pieces and named keys applied) to the read before it runs.
//! * A value that is not what its key reads (a number that is text, a colour that is no colour, a word that is none of the key's) is a **bad value**: the key is dropped, so that its
//!   built-in value applies (a colour: `default`), and one `drawio_style_bad_value` names the key (S-R5, S-R17). A cell is never failed for a style value.
//! * A key the importer does not read changes nothing, and is counted by name in `drawio_style_keys_ignored` (S-R6, S-R38): [`StyleCache::finish`] puts the twenty most frequent in the
//!   report, counted once for each cell that has them. **The four effect keys** (`glass`, `sketch`, `comic`, `rough`; [`Key::is_effect`]) are read as flags and are no ignored keys: the
//!   model task counts each cell that turns one on in `drawio_effect_dropped`.
//! * [`Style::paints`] resolves the colour keywords against the cell's parent, one level and never a loop (S-R17).
//!
//! A style's text is held once, in the [`Style`] that was made from it, and its text values (a picture's data URI, a stencil) are places in it: **a style is never expanded and no
//! value is copied out of it whole**. `image=def(n)` and `shape=def(n)` are read as text; [`keys::def_ref`] says which `def` they name.
use diacraft_sort::SharedSort as _;
pub use keys::{Key, Ty};

/// The direction of a label's paragraphs (S-R40, of the language design): right to left where the style says `textDirection=rtl`, and left to right for every other value
#[cfg(kani)]
mod label_rotation_proofs {
}

    fn of(word: Option<&str>, default: HAlign) -> HAlign {
    fn of(word: Option<&str>, default: VAlign) -> VAlign {
    fn of(word: Option<&str>, default: Direction) -> Direction {
    style: Arc<Style>,
    /// The ignored key names of the text, each with how many times the text names it, by name; the names past [`MAX_IGNORED_NAMES`] are in `other_ignored`.
/// The keys of a style as they are set, piece by piece, in the order of [`Key`].
struct Resolver {
    vals: Vec<(Key, Val)>,
    /// The keys that had a bad value, each once, in the order they were met.
    bad: Vec<Key>,
    seen_bad: [bool; Key::COUNT],
    max_number: f64,
    fn set(&mut self, key: Key, value: &str, text: Val) {
    fn set_static(&mut self, key: &str, value: &'static str) {
    fn apply_named(&mut self, style: &named::Named) {
struct Ignored<'a> {
    names: HashMap<&'a str, u32>,
    other: u32,
    fn add(&mut self, name: &'a str) {
    fn into_sorted(self) -> Box<[(Box<str>, u32)]> {
