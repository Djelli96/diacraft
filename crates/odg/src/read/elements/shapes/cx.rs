
/// What reading the shapes of one part needs.
pub(crate) struct Cx<'a> {
    pub set: &'a StyleSet,
    pub res: &'a mut Resolver,
    pub sheets: &'a Sheets,
    /// The package the drawing was read from, whose parts the pictures' hrefs name; `None` for a flat drawing, which has no parts: its pictures are
    /// inline or linked.
    pub package: Option<&'a Package>,
    pub file: File,
    /// Each shape style worked out, by its graphic and paragraph style.
    pub styles: HashMap<(Option<usize>, Option<usize>, bool), Rc<ShapeStyle>>,
    /// Sections that are the same for many shapes, built once and shared (the model's sections are behind `Arc`): a rectangle's geometry,
    pub shared: &'a mut Shared,
    /// The values of the style set's texts shown in cells, for as long as `set` is borrowed (`texts.rs`).
    pub texts: StyleTexts<'a>,
    /// The part declares ODF 1.0 or 1.1, or no version ([`crate::write::is_legacy`]): it names a shape by `draw:id` alone (`xml:id` is 1.2's), which the model holds as ODF
    /// 1.2 and later say it, beside an `xml:id` of the same value (a visit writes ODF 1.4, which takes `draw:id` only so, and the file written then reads as the file
    /// visited did).
    pub legacy: bool,
}

