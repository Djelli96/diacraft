//! The size of a bullet (`BulletFontSize`): a share of the paragraph's first character, or a size in points.

use super::{check_size, size_cell, size_from_cell};
use crate::draw::Problem;

/// The size of a bullet (`BulletFontSize`): a share of the paragraph's first character, or a size in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BulletSize {
    Percent(f64),
    Points(f64),
}

impl BulletSize {
    /// Its number, and whether that is a share in percent (else a size in points).
    fn amount(self) -> (f64, bool) {
        match self {
            BulletSize::Percent(p) => (p, true),
            BulletSize::Points(q) => (q, false),
        }
    }

    /// The value `BulletFontSize` holds: a share below 0, a size in inches above it.
    pub fn cell(self) -> f64 {
        size_cell(self.amount())
    }

    /// What a `BulletFontSize` holds: above 0 a size, below 0 a share, 0 the size of the text.
    pub fn from_cell(v: f64) -> BulletSize {
        size_from_cell(v, BulletSize::Percent, BulletSize::Points)
    }

    pub(super) fn check(self) -> Result<(), Problem> {
        check_size(self.amount(), ("bullet_size", "bullet_points"))
    }
}
