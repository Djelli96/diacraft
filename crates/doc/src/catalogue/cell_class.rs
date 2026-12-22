/// The three style links, and the family of cells each reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    /// Line cells, leaving out those in a `FillGradient` section.
    Line,
    /// Fill and effect cells, with those in a `FillGradient` section.
    Fill,
    /// Text cells.
    Text,
}

/// The class of a cell: where its value is looked for, in order, before the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CellClass {
    /// `shape-only`: local, master.
    ShapeOnly,
    /// `style-any`: local, master, root style.
    StyleAny,
    /// `fill-family`: local, master, the `FillStyle` chain.
    FillFamily,
    /// `line-family`: local, master, the `LineStyle` chain.
    LineFamily,
    /// `text-family`: local, master, the `TextStyle` chain.
    TextFamily,
    /// `page-sheet`: local, root style.
    PageSheet,
    /// `EnableLineProps`, `EnableFillProps` and `EnableTextProps`: on a style only, read along that style's own link of the
    /// family (our reasoning).
    StyleFlag(Family),
    /// `HideForApply`: on a style only, and the one cell a based-on style does not take: local only.
    StyleLocal,
}

pub(crate) struct DirectEntry {
    pub name: &'static str,
    pub class: CellClass,
    pub kind: ValueKind,
    pub default_formula: Option<&'static str>,
}

impl CellClass {
    /// The style family a cell of this class takes from a style chain, if it takes one.
    pub fn family(self) -> Option<Family> {
        match self {
            CellClass::FillFamily => Some(Family::Fill),
            CellClass::LineFamily => Some(Family::Line),
            CellClass::TextFamily => Some(Family::Text),
            _ => None,
        }
    }
}

