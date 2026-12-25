//! The scale of a drawing: how long a length of the drawing is on paper.

use diacraft_doc::Page;

/// How far the ratio of two whole numbers may be from a scale, in parts of it, and be that scale: the two cells of 1 to 50 in centimetres are each rounded to a double.
const NEAR: f64 = 1e-9;

/// The most a whole number of a scale is, which `settings.xml` holds as an `int`.
const MOST: u32 = 2_147_483_647;

/// The most steps the search of the two whole numbers takes: each at least doubles them.
const STEPS: usize = 40;

/// A length of `paper` on the page is one of `drawing` in the drawing: two whole numbers above 0 with no common factor, which are not both 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Scale {
    pub(super) paper: u32,
    pub(super) drawing: u32,
}

/// What a change of a file makes of its lengths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    /// The lengths on paper, as another program reads them, become the drawing's own.
    ToDrawing,
    /// The drawing's own lengths become those on paper.
    ToPaper,
}

impl Scale {
    /// The scale of `paper` to `drawing`, `None` for 1 to 1 and for what is no scale: the two whole numbers of the fewest digits whose ratio it is.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "both whole numbers are checked to be from 1 to the most")]
    pub(crate) fn of(paper: f64, drawing: f64) -> Option<Scale> {
        let ratio = drawing / paper;
        if !(ratio.is_finite() && ratio > 0.0) {
            return None;
        }
        // The convergents of the continued fraction of the ratio, from the simplest.
        let (mut before, mut last) = ((0.0, 1.0), (1.0, 0.0));
        let mut rest = ratio;
        for _ in 0..STEPS {
            let whole = rest.floor();
            let next: (f64, f64) = (whole * last.0 + before.0, whole * last.1 + before.1);
            let most = f64::from(MOST);
            if !(next.0 <= most && next.1 <= most) {
                return None;
            }
            if next.0 >= 1.0 && next.1 >= 1.0 && (next.0 / next.1 - ratio).abs() <= NEAR * ratio {
                let scale = Scale { paper: next.1 as u32, drawing: next.0 as u32 };
                return (scale.paper != scale.drawing).then_some(scale);
            }
            (before, last, rest) = (last, next, 1.0 / (rest - whole));
        }
        None
    }

    /// The scale of `page`, by its own cells.
    pub(super) fn of_page(page: &Page) -> Option<Scale> {
        let length = |name: &str| page.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number());
        Scale::of(length("PageScale")?, length("DrawingScale")?)
    }

    /// How many times longer a length of the drawing is than it is on paper.
    pub(super) fn factor(self) -> f64 {
        f64::from(self.drawing) / f64::from(self.paper)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/paper/scale/tests.rs"]
mod tests;
