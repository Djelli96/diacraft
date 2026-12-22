//! How one master of the nine Business visual stencils is written down besides its [`Facts`](crate::stencil::family_general::figure::Facts): the fields of its spec the finisher acts on
//! that the General batch's facts do not hold. [`super::extra`] holds one [`Extra`] for each of the 167, in the order of the stencils' masters.

use crate::stencil::dress::FieldDef;
use crate::stencil::meta::ActionRow;

/// What a shape or a member shows when it is dropped (field M6, and M4 for a member).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Words {
    /// No text.
    None,
    /// A word, a label or a number, which may stay (E1 of each spec).
    Plain(&'static str),
    /// A field that shows a value of the shape (a share, a count).
    Field,
    /// An instruction or a placeholder sentence of the reference: DiaCraft copies none of it, and shows nothing.
    Hint,
}

/// A member of a group as the spec records it (M4): its size in inches on the reference's drop, and what it shows.
#[allow(dead_code, reason = "a transcription of the spec: the reference's members, which our drawings do not copy one for one")]
#[derive(Clone, Copy, Debug)]
pub(super) struct MemberFact {
    pub w_in: f64,
    pub h_in: f64,
    pub words: Words,
    /// The spec says the member is not a text target (`IsTextEditTarget` 0).
    pub not_target: bool,
}

/// The style the tester read (M13): the numbers of the line, the fill and the text colour. A colour is `#RRGGBB` or a colour index as text.
#[allow(dead_code, reason = "a transcription of the spec: the text colour is the theme's")]
#[derive(Clone, Copy, Debug)]
pub(super) struct Style {
    pub line_pt: f64,
    pub line_pattern: u8,
    pub begin_arrow: u8,
    pub end_arrow: u8,
    pub fill_pattern: u8,
    pub rounding_mm: f64,
    pub line: &'static str,
    pub fill: &'static str,
    pub fill_back: &'static str,
    pub text: &'static str,
    /// The theme's colours do not reach the shape (`LockThemeColors` 1).
    pub theme_locked: bool,
}

/// What else the spec records of a master: its words, their format, its data, its menu, its drop dialog, its style and its layers.
#[allow(dead_code, reason = "a transcription of the spec: the tests read the fields the finisher does not")]
#[derive(Clone, Copy, Debug)]
pub(super) struct Extra {
    /// The group of the stencil the master stands in (the order table's place).
    pub group: &'static str,
    pub words: Words,
    pub text_pt: f64,
    /// Horizontal and vertical alignment codes: 0 left or top, 1 centre or middle, 2 right or bottom.
    pub align: (u8, u8),
    /// Typing on the shape opens no text editing (`LockTextEdit` 1).
    pub text_locked: bool,
    /// Typing on the group goes to a member (`IsTextEditTarget` 0 on the group).
    pub typing_to_member: bool,
    /// The angle the shape is turned on a drop, in degrees.
    pub turned: f64,
    /// `ObjType` as the tester read it (M12): 0 the program decides, 1 placeable, 2 routable, 8 a group of placeable or routable members.
    pub obj: u8,
    /// `GlueType` (M12): 2 for a line whose ends glue as a connector's do.
    pub glue: u8,
    pub data: &'static [FieldDef],
    /// The Shape Data rows the spec marks hidden.
    pub hidden_data: &'static [&'static str],
    pub menu: &'static [ActionRow],
    /// The Shape Data rows a drop a person makes asks for.
    pub asks: &'static [&'static str],
    pub style: Style,
    pub layers: &'static [&'static str],
    pub members: &'static [MemberFact],
}
