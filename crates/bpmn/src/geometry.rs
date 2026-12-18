//! From the units of a diagram, y down, to inches on the page, y up.

use crate::model::{Frame, Point};
use crate::raw::Bounds;

/// The units in an inch of a diagram that does not say: the pixels of a screen.
pub(crate) const USUAL_UNITS: f64 = 96.0;

/// The space round the drawing on the page, in inches.
pub(crate) const MARGIN: f64 = 0.5;

/// The least strip a pool's name is given the room of, in inches.
const LEAST_STRIP: f64 = 0.1;

/// The units in an inch for a diagram's `resolution`: what it says when that is a number from 1 to 10,000, else the usual ones.
pub(crate) fn units_per_inch(resolution: Option<f64>) -> f64 {
    resolution.filter(|units| (1.0..=10_000.0).contains(units)).unwrap_or(USUAL_UNITS)
}

/// The box round what a page draws, in units of the diagram.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Extent {
    /// The least and the greatest x and y. `None` when nothing is in it yet.
    held: Option<(Point, Point)>,
}

impl Extent {
    pub(crate) fn take(&mut self, (x, y): Point) {
        let (least, most) = self.held.unwrap_or(((x, y), (x, y)));
        self.held = Some(((least.0.min(x), least.1.min(y)), (most.0.max(x), most.1.max(y))));
    }

    pub(crate) fn take_box(&mut self, bounds: &Bounds) {
        self.take((bounds.x, bounds.y));
        self.take((bounds.x + bounds.width, bounds.y + bounds.height));
    }

    /// The box as one, when something with a width and a height is in it.
    pub(crate) fn bounds(&self) -> Option<Bounds> {
        let ((x, y), (right, bottom)) = self.held?;
        (right > x && bottom > y).then_some(Bounds { x, y, width: right - x, height: bottom - y })
    }
}

/// How a page carries the places of a diagram: its extent, and the units in an inch.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Scale {
    least: Point,
    most: Point,
    units: f64,
}

/// A place along x on the page, for the place `x` of a diagram whose least is `least`.
pub(crate) fn across(x: f64, least: f64, units: f64) -> f64 {
    (x - least) / units + MARGIN
}

impl Scale {
    pub(crate) fn new(extent: &Extent, units: f64) -> Scale {
        let (least, most) = extent.held.unwrap_or_default();
        Scale { least, most, units }
    }

    /// The point of the page for a point of the diagram.
    pub(crate) fn point(&self, (x, y): Point) -> Point {
        // The y of a page goes up: the lowest point of the diagram is the one a margin above its foot.
        (across(x, self.least.0, self.units), across(self.most.1, y, self.units))
    }

    pub(crate) fn length(&self, units: f64) -> f64 {
        units / self.units
    }

    pub(crate) fn frame(&self, bounds: &Bounds) -> Frame {
        let centre = self.point((bounds.x + bounds.width / 2.0, bounds.y + bounds.height / 2.0));
        Frame { centre, size: (self.length(bounds.width), self.length(bounds.height)) }
    }

    /// The upper left corner of the drawing on the page.
    pub(crate) fn corner(&self) -> Point {
        self.point((self.least.0, self.least.1))
    }

    /// The size of the page.
    pub(crate) fn page(&self) -> (f64, f64) {
        (self.length(self.most.0 - self.least.0) + 2.0 * MARGIN, self.length(self.most.1 - self.least.1) + 2.0 * MARGIN)
    }
}

/// The strip of a pool's name, `before` wide in the file. `None` when the lanes leave no room for one.
pub(crate) fn strip(before: f64) -> Option<f64> {
    (before >= LEAST_STRIP).then_some(before)
}

/// The least the last lane of a pool is left with, as a share of what it had if all were equal.
const LEAST_SHARE: f64 = 0.1;

/// How thick each lane of a pool `whole` thick is: as thick as the file says, and the last takes what is left. Lanes that leave the last next to nothing are all made thinner by one share. A
/// lane the file gives no thickness is as thick as it would be in a pool of equal lanes.
pub(crate) fn thicknesses(whole: f64, wanted: &[Option<f64>]) -> Vec<f64> {
    let even = whole / wanted.len().max(1) as f64;
    let mut all: Vec<f64> = wanted.iter().map(|thickness| thickness.filter(|units| *units > 0.0).unwrap_or(even)).collect();
    let sum: f64 = all.iter().sum();
    let others = sum - all.last().copied().unwrap_or_default();
    if whole - others >= even * LEAST_SHARE {
        if let Some(last) = all.last_mut() {
            *last = whole - others;
        }
    } else {
        all.iter_mut().for_each(|thickness| *thickness *= whole / sum);
    }
    all
}

#[cfg(kani)]
mod kani_proofs;
#[cfg(test)]
mod tests;
