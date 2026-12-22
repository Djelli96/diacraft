//! The real-file salt: the comparer is shown to compare on the cells of the file it scores, and not only on the synthetic control.
//!
//! **Why.** A calculator that hands back the saved values (an echo) agrees with every cell of a real file, and the fixed control the harness
//! scores first is one small synthetic document: the first recalculation score had 17 of 17 salted control cells caught while an echo scored 100%
//! on the 15.3 million cells of the real sample files. So every file is salted too. For a seeded sample of the real cells that **agreed**, the saved
//! value (or, for a cell compared by its error alone, the saved error) is put right out: a wrong value of its own kind, made so that it cannot
//! agree with what the calculator gave. The cell is then worked out again by the same calculator and compared by the same comparer. A salted cell
//! that is **caught** shows the comparer compares it; one that still agrees means the calculator reads the saved value in place of working it out
//! (an echo), or the comparer cannot tell the two apart, and the run fails.
//!
//! **What is salted.** The first agreed cell of each kind of value in a file (a number, a date, a Boolean, a text, a colour, a currency, a point,
//! a constructor, and an error), so every comparison has a cell, and one more in a thousand of the others, chosen from a fixed seed by the cell's
//! place in the walk (`SaltPolicy`). A file with a cell that agreed has at least one salted cell.
//!
//! **What is not counted as a miss.** Two allowances let a wrong value pass by design, and are counted apart (`RealSalt::by_allowance`): `ATAN2`'s
//! zero-length rule (any saved value agrees where both operands read under 1E-6), and the curve of an elliptical arc's
//! `C` and `D` (`_ELLIPSE_THETA`, `_ELLIPSE_ECC`, `compare.rs`: the angle of a circle is no part of its curve, so a salted angle beside a ratio of 1
//! still names the same ellipse, and so does the other end of an axis). A salted `_ELLIPSE_*` cell of any other kind is caught, and an echo, which
//! agrees by raw value before any allowance is asked, misses every one.
//!
//! **What it costs.** The cells are chosen in the walk and worked out again after it, on the budget the walk left, and the counters of the
//! evaluation are put back after: the salt changes no score and cannot end a run as `budget_exhausted`. A cell whose value is too large to copy
//! is not salted and is counted (`RealSalt::too_large`).

use std::collections::BTreeMap;

use crate::cells::{CellEval, CellKey};
use crate::recalc::SheetPlace;
use crate::value::{CellError, Rgb, Value};
pub const MAX_PLANNED: usize = 20_000;

/// The most misses a report keeps, by place and kind, to say where the comparer failed.
pub const MAX_MISSES_KEPT: usize = 20;

/// How the real cells are chosen.
    fn picks(&self, index: u64) -> bool {
        mix(self.seed ^ index.wrapping_mul(0x9E37_79B9_7F4A_7C15)).is_multiple_of(self.one_in.max(1))
    }
}

/// splitmix64: a well-spread 64-bit number from a 64-bit number.
fn mix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
    fn slot(self) -> usize {
        SaltClass::ALL.iter().position(|c| *c == self).unwrap_or(0)
    }
}

/// How the salted cells came out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaltTally {
    pub salted: u64,
    pub caught: u64,
}

/// A salted cell that still agreed: where it is, by numbers and fixed words, and what it was compared by.
#[derive(Clone, Debug, PartialEq)]
pub struct SaltMiss {
    pub place: SheetPlace,
    pub address: CellAddr,
    pub functions: Vec<String>,
    pub class: SaltClass,
}

/// What salting the real cells of a file found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RealSalt {
    /// Cells salted and worked out again: `salted` is `caught + by_allowance + missed`.
    pub salted: u64,
    /// Salted cells that differed from the calculator's result, as they must.
    pub caught: u64,
    /// Salted cells that agreed only through an allowance a wrong value can pass by design: `ATAN2`'s zero-length rule,
    /// which agrees with any saved value, and the curve of an elliptical arc's pair (`_ELLIPSE_THETA`, `_ELLIPSE_ECC`), which agrees with the angle
    /// of a circle.
    pub by_allowance: u64,
    /// Salted cells that agreed with no allowance to say why: the comparer or the calculator reads the saved value in place of the result.
    pub missed: u64,
    /// Cells chosen and not worked out again, because the budget the walk left was spent.
    pub not_checked: u64,
    /// Agreed cells that were not salted because their value is too large to copy.
    pub too_large: u64,
    /// Salted and caught, by kind of value (every kind with a cell).
    pub by_class: BTreeMap<SaltClass, SaltTally>,
    /// The first misses, at most [`MAX_MISSES_KEPT`].
    pub misses: Vec<SaltMiss>,
}

impl RealSalt {
    /// Whether no salted cell agreed.
    pub fn passed(&self) -> bool {
        self.missed == 0
    }

    pub(crate) fn tally(&mut self, class: SaltClass, caught: bool) {
        let t = self.by_class.entry(class).or_default();
        t.salted += 1;
        t.caught += u64::from(caught);
    }

    /// Adds another file's salt to this one (a source's files).
    pub(crate) fn merge(&mut self, other: RealSalt) {
        self.salted += other.salted;
        self.caught += other.caught;
        self.by_allowance += other.by_allowance;
        self.missed += other.missed;
        self.not_checked += other.not_checked;
        self.too_large += other.too_large;
        for (class, t) in other.by_class {
            let e = self.by_class.entry(class).or_default();
            e.salted += t.salted;
            e.caught += t.caught;
        }
        for miss in other.misses {
            if self.misses.len() < MAX_MISSES_KEPT {
                self.misses.push(miss);
            }
        }
    }
}

}
