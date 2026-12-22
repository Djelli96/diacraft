
/// What became of one row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    /// The row stays, at this `IX` (the same one, or one less because rows before it went).
    Kept(u32),
    /// The row goes. Its references go to the successor the caller chose for it, or to none when the shape keeps no point (a reference that something names is then
    /// refused).
    Removed(Option<Place>),
}

