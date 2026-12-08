//! How the shapes of a set go while a handle of their combined box is dragged: each shape as `shape.resize` with `ids` leaves it, so that the
//! preview is what the release does. The rule is the engine's (`draw::set_factors`): the shape's middle goes where the stretch of the joint box puts it, its own width and height
//! are scaled by the lengths the stretch gives its own axes (a kept axis by 1, a shape locked in proportion by the same factor on both), it keeps its angle, and a shape whose locks
//! leave it alone stays where it is. A one-dimensional shape is carried by the stretch.

use diacraft_engine::draw::set_factors;

use super::geom::P;
use super::scene::{Item, Kind};

/// The stretch that takes the joint box (its lower left `lo`) to the box the handle makes (its lower left `nlo`): the factors along the page's axes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stretch {
    pub lo: P,
    pub nlo: P,
    pub s: (f64, f64),
}

/// What a stretch does to one shape of the set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Go {
    /// Its locks leave it alone: neither sized nor moved.
    Stays,
    /// A one-dimensional shape: every place of it is carried by the stretch.
    Carried,
    /// Its middle goes from `from` to `to` and its own width and height (the axes `radians` turns them to) are scaled by `fx` and `fy`.
    Sized { from: P, to: P, radians: f64, fx: f64, fy: f64 },
}

impl Stretch {
    /// Where the stretch puts a point of the page.
    pub fn map(&self, p: P) -> P {
        (self.nlo.0 + (p.0 - self.lo.0) * self.s.0, self.nlo.1 + (p.1 - self.lo.1) * self.s.1)
    }

    /// What the stretch does to `item`.
    pub fn go(&self, item: &Item) -> Go {
        let one_d = item.kind == Kind::Connector;
        let radians = item.degrees.to_radians();
        match set_factors(one_d, item.size_locks, radians, self.s) {
            None => Go::Stays,
            Some(_) if one_d => Go::Carried,
            Some((fx, fy)) => {
                let from = ((item.corners[0].0 + item.corners[2].0) / 2.0, (item.corners[0].1 + item.corners[2].1) / 2.0);
                Go::Sized { from, to: self.map(from), radians, fx, fy }
            }
        }
    }
}

impl Go {
    /// Where a point of the page that belongs to the shape (its outline, a corner) goes.
    pub fn point(self, stretch: &Stretch, p: P) -> P {
        match self {
            Go::Stays => p,
            Go::Carried => stretch.map(p),
            Go::Sized { from, to, radians, fx, fy } => {
                let (s, c) = radians.sin_cos();
                let d = (p.0 - from.0, p.1 - from.1);
                // Along the shape's own axes, scaled there, and back to the page's.
                let (u, v) = ((d.0 * c + d.1 * s) * fx, (-d.0 * s + d.1 * c) * fy);
                (to.0 + u * c - v * s, to.1 + u * s + v * c)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stretch() -> Stretch {
        Stretch { lo: (0.0, 0.0), nlo: (1.0, 1.0), s: (2.0, 3.0) }
    }

    /// A shape not turned is stretched by the lengths of the page's axes about its middle, which goes where the stretch puts it; a quarter turn swaps the two.
    #[test]
    fn a_shape_is_scaled_along_its_own_axes_about_a_middle_the_stretch_carries() {
        let (from, to) = ((1.0, 1.0), stretch().map((1.0, 1.0)));
        assert_eq!(to, (3.0, 4.0));
        let flat = Go::Sized { from, to, radians: 0.0, fx: 2.0, fy: 3.0 };
        let moved = flat.point(&stretch(), (2.0, 1.5));
        assert!((moved.0 - 5.0).abs() < 1.0e-12 && (moved.1 - 5.5).abs() < 1.0e-12, "{moved:?}");
        // Turned a quarter, its own x is the page's y: the factor of its own width scales the page's y.
        let quarter = Go::Sized { from, to, radians: std::f64::consts::FRAC_PI_2, fx: 3.0, fy: 2.0 };
        let moved = quarter.point(&stretch(), (2.0, 1.5));
        assert!((moved.0 - 5.0).abs() < 1.0e-12 && (moved.1 - 5.5).abs() < 1.0e-12, "{moved:?}");
        assert_eq!(Go::Stays.point(&stretch(), (2.0, 1.5)), (2.0, 1.5));
        assert_eq!(Go::Carried.point(&stretch(), (2.0, 1.5)), (5.0, 5.5));
    }
}
