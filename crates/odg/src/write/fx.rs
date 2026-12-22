//! Shadows, gradients and hatches made in DiaCraft, written natively.
//!
//! **What is written.** A style says what it can for a program that draws it, and DiaCraft's data carries the exact cells, as it does for every cell the markup cannot say whole:
//!
//! * **A shadow**: `draw:shadow`, `-color`, `-opacity`, `-offset-x` and `-offset-y` are the cells' own (`stylemap`), which the reader gives back; the type 1 comes with a visible shadow
//!   ([`display_of`] says so to the rebuild). The blur and the size are carried. **An inner shadow** ([`inner_shadow`]) is written hidden, since ODF has none, and its cells are carried.
//! * **A hatch**: a pattern of 2 to 7, 13 to 16 and 19 to 23 is a `draw:hatch` of DiaCraft's own in `office:styles` ([`HatchKey`]: its name says the number and the colour of the
//!   marks), named by `draw:fill-hatch-name`, over the ground of `draw:fill-color` (`draw:fill-hatch-solid`). The pattern, the marks and the ground are carried; the reader gives back the solid
//!   stand-in, which [`Display`] tells the rebuild. A stipple (8 to 12, 17, 18 and 24) is drawn as one flat mixture of its two colours (`render`'s `pattern.rs`), and ODF has no such
//!   fill, so it stays as it was: carried, with the marks' colour as its fill.
//! * **A gradient**: a `draw:gradient` of DiaCraft's own in `office:styles` ([`GradientKey`]: its name says its layout, its angle and its stops, so that the element is made
//!   from the name, as a line end's marker is made from its number), with the stops beyond two (or not at 0 and 1) as `loext:gradient-stop` children, the form LibreOffice reads (measured:
//!   LibreOffice 26.8.2.2 reads no `svg:linearGradient` fill). The stops' colours and places are what the name holds; their transparency, the angle's exact value and everything else are carried.
//!
//! **The measures** (LibreOffice 26.8.2.2 as a black box, in the task's report): `draw:angle` turns the gradient **counterclockwise** as seen on the page from a start at the top (0 is top to
//! bottom, 90 is left to right), and a number with no unit is degrees, so DiaCraft's angle *a* (clockwise from the right) is `draw:angle` = 90 − *a* degrees, written with `deg`. In a
//! radial or rectangular gradient the **start** colour is at the outer edge and the end colour at the centre, so the first stop of the rows (position 0, at the origin) is the end colour. A hatch's
//! `draw:rotation` is degrees counterclockwise from the right and a number with no unit is tenths of a degree, so `deg` is always written; `draw:distance` is measured across the lines.
//!
//! Every definition is **made from its name** ([`Def::of_name`]), so a save that names one adds it when the file lacks it and takes it out when no style names it after the save, by the
//! machinery that line ends use (`markers.rs`).
use crate::read::names::Ns;
/// The namespace of LibreOffice's extension, in which its gradient stops and its shadow's blur are written.
pub(crate) const LOEXT_URI: &str = crate::read::names::LOEXT_URI;
            super::tiles::picture_name(self.hash)
        )
    }
}

/// [`GradientKey::lo_scale`] of the layout `dir` (`FillGradientDir`): 2 from a corner, the root of 5/4 over the root of 1/2 from the middle of an edge, and 1 from the centre and for the layouts
/// with no centre. The reader divides a file's places by the same number (`read/gradient.rs`), so that a gradient it reads is the one this module would write.
    fn valid(&self) -> bool {
        repeat: super::tiles::TileRepeat,
        width: u32,
        height: u32,
    },
}

/// ODF's counterclockwise from a start at the top (measured, see the module's documentation).
            let size = |name: &str| super::own::cell_number(sheet, name).unwrap_or(f64::NAN);
    let tile = super::tiles::find(super::tiles::used_name(&formula.source)?)?;
        let op = |local: &'static str, val: Val| Op { prop: super::stylemap::GRAPHIC, ns: Ns::Draw, local, val };
        let mut ops = match self {
            Fill::Gradient(g) => {
                let mut ops = super::stylemap::fill_ops("gradient");
                let mut ops = super::stylemap::fill_ops("hatch");
                let mut ops = super::stylemap::fill_ops("solid");
                let mut ops = super::stylemap::fill_ops("bitmap");
                ops.push(op("fill-image-name", Val::Text(def.name())));
                ops.push(Op { prop: super::stylemap::GRAPHIC, ns: Ns::Style, local: "repeat", val: Val::Text(repeat.word().to_owned()) });
                if *repeat != super::tiles::TileRepeat::Stretch {
/// **Whether the shape's shadow is an inner one**: the value of its own `ShapeShdwType` is 3, whatever formula gives it. ODF has no inner shadow, so a visible `draw:shadow`
/// would draw an outer one at the same offsets: the shadow is written hidden and its cells ride in DiaCraft's data (the owner's ruling (a)).
mod tests {
    use super::*;

    fn gradient(dir: u8, angle: u16, stops: &[(u32, u16)]) -> GradientKey {
        assert!(
            gradient(13, 0, &[(0, 0), (1, 1000)]).element("draw", "svg", "").contains("draw:style=\"rectangular\" draw:cx=\"50%\" draw:cy=\"50%\"")
        );
}
