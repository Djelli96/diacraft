//! The attributes of DiaCraft's own that a page of a draw.io file holds: its measurement units, and whether its sizes are times a drawing scale.

/// What `diacraftUnits` may hold: the `U` code of every unit a page can measure in, a length or a unit of time. First the
/// twenty of Page Properties' Measurement units list, in its order, then the rest: the nautical mile, the drawing, page, type and
/// duration default units and the two typographic compounds. A test of the engine holds the list to the units the engine measures pages in.
pub const PAGE_UNIT_CODES: [&str; 27] = [
    "IN_F", "F_I", "YD", "MI_F", "IN", "FT", "MI", "MM", "CM", "M", "KM", "P", "PT", "C", "D", "EW", "ED", "EH", "EM", "ES", "NM", "DL", "DP", "DT",
    "DE", "C_D", "P_PT",
];

/// The `diagram` attribute that holds a page's measurement units, DiaCraft's own.
pub const UNITS_ATTRIBUTE: &str = "diacraftUnits";

/// The attribute, `1`, of a page whose sizes on paper were written times its `pageScale`, a drawing scale: on the `diagram` of a file, which draw.io keeps when it saves the file again,
/// and on the model of a copy, which has no `diagram`.
pub const SCALED_ATTRIBUTE: &str = "diacraftScaled";

/// The code a value of `diacraftUnits` names: one of [`PAGE_UNIT_CODES`] in any case of letters, with white space at its ends left out. `None` for anything else, an empty
/// value included.
pub(crate) fn page_unit_code(text: &str) -> Option<&'static str> {
    let text = text.trim();
    PAGE_UNIT_CODES.iter().copied().find(|code| code.eq_ignore_ascii_case(text))
}
