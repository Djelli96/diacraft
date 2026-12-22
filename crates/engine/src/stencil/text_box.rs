//! The shape the Text tool makes: a box of text on the page with no master (`docs/editing-commands.md`).
//!
//! Our rule (no specification gives the cells of a text box). A text box is a **shape with no master**, holding its own cells:
//!
//! * *Why no master.* The feature's grade says the Text tool "makes a box of text independent of any shape" (Text tool and
//!   text boxes), so the box is not an instance of a stencil's master. Files hold such shapes as a matter of course: 126,699 page shapes with no
//!   master at any depth are nameless, and every page shape with no master carries its style links
//!   (135,527 of them). A master would add a master to every drawing, with no stencil to belong to and a name in the
//!   document's list of masters that no person chose.
//! * *Its cells.* The pose cells a shape made from a master has (`PinX`, `PinY`, `Width`, `Height`, `LocPinX` and `LocPinY` as the formulas written on
//!   creation, `Angle`, `FlipX`, `FlipY`), the seven `Text Transform` cells with the formulas a public page prints as the ones written on creation
//!   And the links to the root style, as the shapes of real files have them. It is **linked to the root style**
//!   So its text is the root's: 12 point, black, in the middle of its block with the root's margin.
//! * *Taking fill, line and effects.* One `Geometry` section holds a rectangle that fills the box, with `NoFill` 0 and `NoLine` 0, and the shape holds
//!   `FillPattern` 0 and `LinePattern` 0 of its own: it paints nothing until a fill or a line is chosen, and then `shape.format`
//!   makes the pattern solid and the path takes the colour. A box with no path would have nothing to fill.
//! * *Connection points.* The four middles of the sides, as the Rectangle master has them, so that a connector can be glued to a text box.
//! * *Name.* None: a nameless shape answers `Sheet.<id>` to `NAME()`.
//! * *Size.* 1 inch by 0.25 inch unless the caller says (a drag), and it does not grow with its text: it holds no formula for its size. `calc` works
//!   `TEXTHEIGHT` and `TEXTWIDTH` out (the text laid out by `crates/text`, in the faces of `engine::measure`), so a box that is to size
//!   itself by them can, and the dependency graph follows what they read (the formats, tab stops and margins of the text, the page's scale); the
//!   box does not yet.
//!
//! (a vertical box holds `TextDirection` 1; the size and the place are the
//! reference's, observed 2026-12-10). A vertical text box is the same shape with `TextDirection` 1 of its own, so its words run down it. Without a size it
//! is 0.3194 inch wide and 2.1111 inches tall. A click with its tool does not put the box's middle on the click: one click at (4, 6) made the box with its
//! pin at (3.8667, 6.1333), so the middle goes 0.1333 inch left of the click and 0.1333 inch above it ([`text_box_click_offset`]). A drag keeps the size
//! dragged.
use super::{MasterSpec, More, Outline, SIDES, flagged_section, geometry, length, length_formula, plain, put};
pub const TEXT_BOX_WIDTH: f64 = 1.0;
/// The height of a text box made without a size, in inches.
pub const TEXT_BOX_HEIGHT: f64 = 0.25;
pub(super) fn rectangle(width: f64, height: f64) -> Section {
pub(super) fn sides(width: f64, height: f64) -> Section {
    super::connections(&MasterSpec {
/// The text block as shares of the box: left, bottom, width, height.
#[derive(Clone, Copy)]
}
