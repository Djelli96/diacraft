//! The key table of draw.io's library shapes (S-R50): which names of draw.io's stencil
//! libraries stand for one of DiaCraft's own masters, or for one of the outlines of M-GEO.
//!
//! **One data file** (`library_keys.tsv`, read with `include_str!` and parsed once): a header line `key<TAB>master<TAB>kind<TAB>condition`, then a row for each key. The **key** is a `shape` value as
//! draw.io writes it, or, for a shape that names its icon by another key (`resIcon`, `prIcon`, `grIcon`), the shape and the icon joined by `|`. The **master** is the id of a built-in
//! master of the engine (which resolves it, and whose test holds every row to it), or the name of an outline for a row of kind `figure`. The **kind** is `master` or `figure`.
//!
//! **The condition** is for the names whose master the style's values choose (the block arrows; the BPMN shapes): such a name has several rows, and the first, in
//! the file's order, whose condition the style meets is its row ([`choose`]). A condition is `any`, which every style meets, or clauses joined by `;`, all of which must be met:
//! `name>0` (a number above zero), `name=0` (the number zero), `name=word`, where several words are joined by `|`, `name=*end` (a word that ends so) or `name absent` (a key the style
//! gives no value). A style that does not set a key has draw.io's own value for it: `direction` east, `notch` 0, `dy` 0.6, and none for any other. A row with no condition is met by a
//! shape that is not turned by `direction` (item 3), and a name has no row after one such. The condition `turns`, which stands alone, is met in every `direction` and says that
//! the open turns the master by it: the row of an annotation. A name has no row after one with `turns` either.
//!
//! The file is read **only while a draw.io file is read**: no key is an alias, a search word, a listing or a tooltip of DiaCraft's.
//!
//! **A block arrow that stays a box** (no row's condition is met, or its name has no row) keeps what its style gave `direction`, `dy` and `notch` in the `User` row
//! [`ARROW_VALUES_ROW`] beside its name, and a save writes them back, so that draw.io draws the same arrow again ([`arrow_values`], [`arrow_values_of`]).
//!
//! **A BPMN or C4 shape** keeps in the `User` row [`VALUES_ROW`] what a save needs of its style: one that stays a box, every value that drew it ([`box_values`], [`values_of`]); one
//! drawn as a master, only the file's own value where several would have chosen its row (an intermediate event's `outline`, the `symbol` of the older gateway form), which a save
//! writes with the row's other values ([`Row::kept_values`], [`Row::written_from`]).

/// The table's text.
const TABLE: &str = include_str!("library_keys.tsv");
/// The `User` row of a block arrow that stays a box: the values of its style that drew it, as [`arrow_values`] writes them. A `static`: every public constant of this crate that begins
pub fn arrow_values<'s>(shape: &str, value: impl Fn(&str) -> Option<&'s str>) -> Option<String> {
/// The keys and values of `kept`, a text [`arrow_values`] wrote, that may be written into a style. A drawing's file holds the text, so each is checked again, and nothing but these
/// The `User` row of a BPMN or C4 shape that keeps values of its style for the save ([`box_values`], [`Row::kept_values`]). A `static`, as [`ARROW_VALUES_ROW`] is.
pub fn box_values<'s>(shape: &str, value: impl Fn(&str) -> Option<&'s str>) -> Option<String> {
/// The keys and values of `kept`, the text of a [`VALUES_ROW`], that may be written into the style of a shape named `shape`. A drawing's file holds the text, so each is checked
enum Test {
    fn meets(self, value: &str) -> bool {
    fn has_several(self) -> bool {
fn clause(text: &'static str) -> Option<(&'static str, Test)> {
    fn condition(&self) -> &'static str {
    /// What a shape drawn by this row keeps of its style for the save, in [`VALUES_ROW`]: `key=value` for each key of the condition that several words meet, with the word `value`
    /// gives it. `None` for a row that can say all it writes, and for a library that keeps no values ([`box_values`]' two).
    pub fn kept_values<'s>(&self, value: impl Fn(&str) -> Option<&'s str>) -> Option<String> {
    /// [`Row::written`], with the file's own word, which `kept` holds ([`Row::kept_values`]), for each key it still meets the row with. A drawing's file holds the text, so it is checked.
fn parse(text: &'static str) -> Table {
mod tests {
    use super::*;
        let masters = [
            ("annotation_1", "bpmn.text-annotation"),
            ("annotation_2", "bpmn.text-annotation"),
            ("process", "process"),
            ("decision", "decision"),
            ("terminator", "terminator"),
            ("data", "data"),
            ("database", "flowchart-misc.database"),
            ("document", "document"),
            ("document2", "document"),
            ("multi-document", "multiple_documents"),
            ("predefined_process", "predefined_process"),
            ("manual_input", "manual_input"),
            ("manual_operation", "manual_operation"),
            ("preparation", "preparation"),
            ("on-page_reference", "on_page_reference"),
            ("off-page_reference", "off_page_reference"),
            ("display", "display"),
            ("delay", "delay"),
            ("internal_storage", "internal_storage"),
            ("stored_data", "external_data"),
            ("or", "summing_junction"),
            ("or_2", "or"),
            ("summing_function", "or"),
            ("summing_junction", "summing_junction"),
            ("collate", "flowchart-misc.collate"),
            ("sort", "flowchart-misc.sort"),
            ("merge_or_storage", "flowchart-misc.merge"),
            ("extract_or_measurement", "flowchart-misc.extract"),
            ("direct_data", "database"),
        ];
        let masters = [
            ("rect", "rectangle"),
            ("isocube", "cube"),
            ("4_point_star_2", "star_4"),
            ("6_point_star", "decorative.star-6"),
            ("8_point_star", "decorative.star-8"),
            ("star", "decorative.star-5"),
            ("acute_triangle", "triangle"),
            ("orthogonal_triangle", "right_triangle"),
            ("pentagon", "pentagon"),
            ("octagon2", "octagon"),
            ("donut", "donut"),
            ("drop", "drop"),
            ("no_symbol", "no_symbol"),
            ("pointed_oval", "pointed_oval"),
            ("pyramid", "pyramid"),
            ("plaque", "plaque"),
            ("frame", "frame"),
            ("frame_corner", "frame_corner"),
            ("diag_stripe", "diagonal_stripe"),
            ("half_circle", "semi_circle"),
            ("cone", "cone"),
            ("cone2", "cone"),
            ("diag_snip_rect", "snip_diagonal_corner_rectangle"),
            ("diag_round_rect", "round_diagonal_corner_rectangle"),
            ("corner_round_rect", "single_round_corner_rectangle"),
            ("heart", "decorative.heart"),
            ("flash", "decorative.lightning-bolt"),
            ("smiley", "decorative.smiling-face"),
            ("moon", "decorative.moon"),
            ("sun", "decorative.sun"),
            ("wave2", "decorative.wave"),
        ];
        for (name, master) in masters {
        let table =
            parse("key\tmaster\tkind\tcondition\nk\tone\tmaster\tturns\nk\ttwo\tmaster\tdy>0\nj\tthree\tmaster\tdy>0\nj\tfour\tmaster\tturns\n");
    /// The row a shape named `mxgraph.arrows2.<name>` with the style values `set` is drawn by.
    fn arrow(name: &str, set: &[(&str, &str)]) -> Option<&'static str> {
        for (name, master) in [
            ("stripedArrow", "arrows.striped"),
            ("bendArrow", "arrows.bent"),
            ("uTurnArrow", "arrows.u-turn"),
            ("triadArrow", "arrows.left-right-up"),
        ] {
        let table =
            parse("key\tmaster\tkind\tcondition\nk\tone\tmaster\tdy>0\nk\ttwo\tmaster\tnonsense\nk\tthree\tmaster\t\nk\tfour\tmaster\tdy=0\n");
    fn drawn(name: &str, set: &[(&str, &str)]) -> Option<&'static str> {
    /// The owner's question: a call activity is DiaCraft's Call Activity, though as first written gave it no row.
        let masters = [
            ("person", "c4.person"),
            ("person2", "c4.person"),
            ("webBrowserContainer", "c4.container"),
            ("webBrowserContainer2", "c4.container"),
            ("mobileDeviceContainer", "c4.container"),
        ];
        for (name, master) in masters {
    /// The rows of the key `mxgraph.<name>` for the master `target`.
    fn row(name: &str, target: &str) -> &'static Row {
    /// With the owner's ruling: a save writes the values that chose the master, and where several would, the file's own, which the shape keeps.
    /// The owner's ruling (b): a BPMN or C4 shape left as a box keeps the values that drew it, and a save writes back only those keys with such values.
        assert_eq!(
            written("mxgraph.bpmn.event", "outline=end;direction=north"),
            ["direction=north", "outline=end"],
            "in the order a save writes them"
        );
        let long = format!("outline={}", "a".repeat(MOST_VALUE_BYTES + 1));
        for (name, kept) in [
            ("mxgraph.bpmn.task", "fillColor=red;shape=image;image=a.png;symbol=x y;outline=;gwType=a=b"),
            ("mxgraph.bpmn.task", long.as_str()),
            ("mxgraph.arrows2.arrow", "direction=west"),
            ("mxgraph.bpmn.task", ""),
        ] {
}
