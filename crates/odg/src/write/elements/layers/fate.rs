//! What became of a row of a page's `Layer` section since the drawing was read or last saved in place.

/// What became of a row of the baseline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Fate {
    /// The page has a row of the same name.
    Stays,
    /// The page has no row of the name, and a row of the same number under this one.
    Renamed(String),
    /// Neither.
    Removed,
}
