
/// What the pane remembers: the tab, the sections of the Effects tab that are open, and the colours the Solid fill and Solid line choices start from when the shape has none
/// (the last colour any shape had).
#[derive(Debug)]
pub struct FormatState {
    pub tab: FormatTab,
    /// Which sections of the Effects tab are open (`effect_sections.rs`).
    pub(crate) effects: Sections,
    /// Which sections of the Fill & Line tab are open (`section_folds.rs`).
    pub(crate) folds: FillLineFolds,
}

impl Default for FormatState {
    fn default() -> Self {
        // **Ours** (no specification says what Solid fill starts as): a light blue for a fill and the dark grey a line usually is.
        FormatState {
            tab: FormatTab::FillLine,
            effects: Sections::default(),
            folds: FillLineFolds::default(),
            solid_fill: "#cfe2f3".to_owned(),
            solid_line: "#404040".to_owned(),
