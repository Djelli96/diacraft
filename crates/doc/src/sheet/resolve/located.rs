/// A source, and the cell found there.
#[derive(Clone, Debug, PartialEq)]
pub struct Located<'a> {
    pub source: Source,
    /// The cell itself; `None` when the source is [`Source::Default`].
    pub cell: Option<&'a Cell>,
}

impl Located<'_> {
