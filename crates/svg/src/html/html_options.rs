#[derive(Clone, Debug, PartialEq)]
pub struct HtmlOptions {
    /// The `<title>` of the file and its heading.
    pub title: String,
    /// The language the drawing states (`en`, `pt-BR`), for the `lang` of the `<html>` element: written only when it is a tag of letters, digits and hyphens.
    pub lang: Option<String>,
    /// CSS pixels to a paper inch: 96 is CSS's own.
    pub px_per_inch: f64,
    /// The colour of every page's paper; `None` leaves the pages transparent.
    pub paper: Option<Rgba>,
    pub text: TextMode,
    /// Whether each page has its "Shape data" table (when it has rows).
    pub details: bool,
}

impl Default for HtmlOptions {
    fn default() -> HtmlOptions {
        HtmlOptions {
            title: String::new(),
            lang: None,
            px_per_inch: 96.0,
            paper: Some(Rgba::WHITE),
            text: TextMode::AsText,
            details: true,
            max_bytes: MAX_EXPORT_BYTES,
