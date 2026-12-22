/// One paragraph of a shape's text.
pub(crate) struct Paragraph {
    pub text: String,
    /// The language of each stretch of `text`, counted in its characters.
    pub spans: Vec<Span>,
    /// The character of the shape's editable text the paragraph starts at.
}

impl Paragraph {
    /// The character of the shape's editable text that character `at` of [`Paragraph::text`] is (or, for the end of a range, the one it ends before).
    pub(crate) fn editable(&self, at: usize) -> usize {
        self.start.saturating_add(at).saturating_sub(self.fields.partition_point(|&field| field < at))
    }
}

