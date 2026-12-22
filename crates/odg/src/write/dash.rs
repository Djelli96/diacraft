//! The dashes of DiaCraft's own: the `draw:stroke-dash` elements a save adds to
//! `office:styles` of `styles.xml`, and the name a style gives to name one.
//!
//! * **Names**: DiaCraft's own dash for `LinePattern` *n* (2 to 23) is `DiaCraft_20_dash_20_<n>`, and `DiaCraft_20_dash_20_<n>_20_flat` for the form a flat cap (`LineCap` 1) draws. The number has
//!   no sign and no leading zero. The display name has spaces (`DiaCraft dash 5 flat`) and is always written, since LibreOffice builds a definition's name from it again. The reader knows a dash
//!   by its name and its lengths ([`crate::read::props`], `dash_pattern`), so a definition the file holds under the name is used as it is.
//! * **Lengths**: percentages of the line's weight, so the dash follows the weight as the table's marks and gaps do, and no length is in points. Every pattern of the table has at most
//!   two lengths of mark and one of gap, so it is the form ODF says: `draw:dots1` marks of `draw:dots1-length`, then `draw:dots2` marks of `draw:dots2-length`, each followed by a gap of
//!   `draw:distance` ([`Form`]). A mark of 0 is a dot: its length is `0%`, and the cap draws it (a round cap a round dot, a square one a square dot).
//! * **The flat form**: the table's lists are for a round or projecting cap, which adds half a weight past each end of a mark. Under a flat cap each mark is a weight longer and each gap a
//!   weight shorter, so that the mark as seen is the same under all three caps: `DiaCraft_20_dash_20_3_20_flat` is a mark of `100%` and a gap of `400%`.
//! * **`draw:style`** is `rect` always: the cap is the style's `svg:stroke-linecap`, as LibreOffice writes its own dashes. (Measured, LibreOffice 26.8.2.2: `rect` and `round` draw alike under an
//!   explicit cap.)
//! * **Only the patterns of the table** have a dash. A pattern past 23, a custom one (254, a master as the pattern) and a fraction have none: the cell is carried by DiaCraft's
//!   data and the style says nothing of the stroke's pattern.

use crate::read::props::{DASH_PREFIX, FLAT_SUFFIX, PATTERNS, own_dash};
/// A length in weights as a percentage, whole: `None` for one that is no number or is past a thousand weights (the table's longest is 39).
    /// The attributes of the element, each by its local name in the `draw` namespace and in the order they are written: the name, the display name, the style, the first kind of mark and its
    /// length, the second kind and its length when the pattern has one, and the distance. `None` for a key that has no form.
#[cfg(test)]
mod tests {
        for bad in [
            format!("{DASH_PREFIX}{long}5"),
            format!("{DASH_PREFIX}5{}", FLAT_SUFFIX.repeat(1 << 16)),
            format!("{DASH_PREFIX}{}", "9".repeat(1 << 20)),
        ] {
}
