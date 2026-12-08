//! How one master of the org chart stencils is written down for the finisher: its family, its kind, and the fields of its spec the generic build does not act on (the text of M6, the handle of
//! M8).

#![allow(
    dead_code,
    reason = "the positions, the titles and the lines are built to the position group contract, which uses the rest of this vocabulary"
)]

/// The eleven families of org chart shapes (and the other specs' R3): DiaCraft's own names and looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Look {
    Outline,
    Shaded,
    Round,
    Tab,
    Stack,
    Raised,
    Spacious,
    SideBar,
    Underline,
    Split,
    Compact,
}

impl Look {
    /// Every family, in the stencils' order in More Shapes (owner ruling, 2026-11-29, option (b)): More Shapes keeps this order; the Change Style gallery is [`Look::GALLERY`].
    pub(crate) const ALL: [Look; 11] = [
        Look::Outline,
        Look::Shaded,
        Look::Compact,
        Look::Round,
        Look::Tab,
        Look::Stack,
        Look::Raised,
        Look::Spacious,
        Look::SideBar,
        Look::Split,
        Look::Underline,
    ];

    /// The ten families of the Change Style (Families) gallery, in the reference's order (owner ruling, 2026-11-30, Q38-C (a)): no Cards. Compact is DiaCraft's name for the
    /// reference's Cards, so it is no tile. That is DiaCraft's own rule: `orgchart.change_family` still takes `compact`, so a drawing that already uses it keeps working.
    pub(crate) const GALLERY: [Look; 10] =
        [Look::Outline, Look::Tab, Look::SideBar, Look::Split, Look::Shaded, Look::Round, Look::Stack, Look::Spacious, Look::Underline, Look::Raised];

    /// The id `orgchart.change_family` takes: the stencil's id without its `orgchart-` prefix.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Look::Outline => "outline",
            Look::Shaded => "shaded",
            Look::Round => "round",
            Look::Tab => "tab",
            Look::Stack => "stack",
            Look::Raised => "raised",
            Look::Spacious => "spacious",
            Look::SideBar => "side-bar",
            Look::Underline => "underline",
            Look::Split => "split",
            Look::Compact => "compact",
        }
    }

    /// The family's name, as the gallery shows it.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Look::Outline => "Outline",
            Look::Shaded => "Shaded",
            Look::Round => "Round",
            Look::Tab => "Tab",
            Look::Stack => "Stack",
            Look::Raised => "Raised",
            Look::Spacious => "Spacious",
            Look::SideBar => "Side Bar",
            Look::Underline => "Underline",
            Look::Split => "Split",
            Look::Compact => "Compact",
        }
    }

    /// The id of the family's stencil.
    pub(crate) fn stencil(self) -> &'static str {
        match self {
            Look::Outline => "orgchart",
            Look::Shaded => "orgchart-shaded",
            Look::Round => "orgchart-round",
            Look::Tab => "orgchart-tab",
            Look::Stack => "orgchart-stack",
            Look::Raised => "orgchart-raised",
            Look::Spacious => "orgchart-spacious",
            Look::SideBar => "orgchart-side-bar",
            Look::Underline => "orgchart-underline",
            Look::Split => "orgchart-split",
            Look::Compact => "orgchart-compact",
        }
    }

    /// The family of the word `word` ([`Look::word`]), or of its stencil's id.
    pub(crate) fn parse(word: &str) -> Option<Look> {
        Look::ALL.into_iter().find(|l| l.word() == word || l.stencil() == word)
    }
}

/// What a master of a family is: one of the seven positions by rank, a group master, a title or a reporting line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Kind {
    Executive,
    Manager,
    Position,
    Assistant,
    Consultant,
    Vacancy,
    Staff,
    TeamFrame,
    MultipleShapes,
    ThreePositions,
    Title,
    TitleDate,
    DynamicConnector,
    DottedLineReport,
    DirectAdditionalManager,
}

impl Kind {
    /// The seven positions, by rank: the order of the Change Position Type flyout.
    pub(crate) const POSITIONS: [Kind; 7] =
        [Kind::Executive, Kind::Manager, Kind::Position, Kind::Assistant, Kind::Consultant, Kind::Vacancy, Kind::Staff];

    /// The word of a position's kind: the value of its marker `User.DiaCraftOrgPosition` and the name of its menu row; `None` for a master that is no position.
    pub(crate) fn word(self) -> Option<&'static str> {
        Some(match self {
            Kind::Executive => "Executive",
            Kind::Manager => "Manager",
            Kind::Position => "Position",
            Kind::Assistant => "Assistant",
            Kind::Consultant => "Consultant",
            Kind::Vacancy => "Vacancy",
            Kind::Staff => "Staff",
            _ => return None,
        })
    }

    /// The position of the marker's word `word`.
    pub(crate) fn of_word(word: &str) -> Option<Kind> {
        Kind::POSITIONS.into_iter().find(|k| k.word().is_some_and(|w| w.eq_ignore_ascii_case(word.trim())))
    }

    /// The part of a master's id after its stencil's.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Kind::Executive => "executive",
            Kind::Manager => "manager",
            Kind::Position => "position",
            Kind::Assistant => "assistant",
            Kind::Consultant => "consultant",
            Kind::Vacancy => "vacancy",
            Kind::Staff => "staff",
            Kind::TeamFrame => "team-frame",
            Kind::MultipleShapes => "multiple-shapes",
            Kind::ThreePositions => "three-positions",
            Kind::Title => "title",
            Kind::TitleDate => "title-date",
            Kind::DynamicConnector => "dynamic-connector",
            Kind::DottedLineReport => "dotted-line-report",
            Kind::DirectAdditionalManager => "direct-additional-manager",
        }
    }

    pub(crate) fn is_position(self) -> bool {
        self.word().is_some()
    }

    /// The rank of a position, 0 the strongest: what a family's accent steps down by.
    pub(crate) fn rank(self) -> usize {
        Kind::POSITIONS.iter().position(|k| *k == self).unwrap_or(2)
    }
}

/// A text block of shares of the box `w` by `h`, its local pin at `loc` (shares of the block) standing at the shares `x`, `y` of the box (M6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Block {
    pub w: f64,
    pub h: f64,
    pub x: f64,
    pub y: f64,
    pub loc: (f64, f64),
}

/// The finisher's facts of one master.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Org {
    pub identity: (u16, u16),
    pub look: Look,
    pub kind: Kind,
    /// The text size in points (M6).
    pub text_pt: f64,
    /// `HorzAlign` and `VerticalAlign` (M6).
    pub align: (u8, u8),
    /// Left, right, top and bottom margins in points (M6).
    pub margins: [f64; 4],
    pub block: Option<Block>,
    /// The words the master shows on drop (M6), where it shows some.
    pub shows: &'static str,
    /// The control handle's place, in shares of the box (M8), for a master with one.
    pub handle: Option<(f64, f64)>,
}
