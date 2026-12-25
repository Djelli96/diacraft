//! The wire legs round one attempt's area, listed by the line each lies on, so that a run of the search is asked only of the legs on the lines near it.

use crate::buckets::{Leg, MAX_AREA_VISITS, MAX_QUERY_VISITS, Wires};
use crate::geom::Rect;
use crate::search::MAX_AREA_WIRES;
use crate::work::{Step, Work};

use super::Spent;

/// The legs round an area, listed by line: the level ones by their `y` and the upright ones by their `x`.
#[derive(Default)]
pub(crate) struct AreaLegs {
    /// The legs in the order they were gathered, which is the order their costs are added in.
    legs: Vec<Leg>,
    /// Of each level leg its `y` and its place in `legs`, in the order of the `y`s.
    level: Vec<(f64, usize)>,
    /// The same for the upright legs, by `x`.
    upright: Vec<(f64, usize)>,
    /// The places the last question found.
    found: Vec<usize>,
}

impl AreaLegs {
    /// Takes in the legs that meet `area` grown by the `spacing`, which is as far as a run in the area is asked about, and gives back those that meet the area itself,
    /// the ones that add lines to its grid. `Err` when the work ran out, the gather was cut or more than [`MAX_AREA_WIRES`] wires meet the area.
    pub(crate) fn gather(&mut self, wires: &Wires, area: &Rect, spacing: (f64, f64), work: &mut Work) -> Result<Vec<Leg>, Spent> {
        let cut = wires.legs_capped(&area.grown(spacing.0, spacing.1), work, &mut self.legs, MAX_AREA_VISITS);
        let own: Vec<Leg> = self.legs.iter().filter(|l| l.rect().meets(area)).copied().collect();
        let mut ids: Vec<u32> = own.iter().map(|l| l.wire).collect();
        ids.sort_unstable();
        ids.dedup();
        let count = self.legs.len() as u64;
        if work.is_spent() || cut || ids.len() > MAX_AREA_WIRES || !work.charge_for(Step::Line, count) {
            return Err(Spent);
        }
        work.walk(Step::Line, count);
        self.list();
        Ok(own)
    }

    /// Makes the two lists of the legs taken in.
    fn list(&mut self) {
        self.level.clear();
        self.upright.clear();
        for (place, leg) in self.legs.iter().enumerate() {
            if leg.level {
                self.level.push((leg.a.y, place));
            } else {
                self.upright.push((leg.a.x, place));
            }
        }
        // Stable sorts: the legs of one line stay in the order they were gathered, on every machine.
        self.level.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.upright.sort_by(|a, b| a.0.total_cmp(&b.0));
    }

    /// The legs taken in that meet `window`, a box inside the grown area, into `out`, which is emptied first, in the order they were gathered. Every leg on a line
    /// that crosses the window is looked at and charged, [`MAX_QUERY_VISITS`] at most. `true` when the question was cut, by that limit or by the work.
    pub(crate) fn meeting(&mut self, window: &Rect, work: &mut Work, out: &mut Vec<Leg>) -> bool {
        out.clear();
        let level = on_lines(&self.level, window.y0, window.y1);
        let upright = on_lines(&self.upright, window.x0, window.x1);
        let all = level.len() + upright.len();
        let looked = all.min(MAX_QUERY_VISITS);
        if !work.charge_for(Step::Visit, looked as u64) {
            return true;
        }
        work.walk(Step::Visit, looked as u64);
        let legs = &self.legs;
        let places = level.iter().chain(upright).take(looked).map(|&(_, place)| place);
        self.found.clear();
        self.found.extend(places.filter(|&place| legs.get(place).is_some_and(|l| l.rect().meets(window))));
        self.found.sort_unstable();
        out.extend(self.found.iter().filter_map(|&place| legs.get(place).copied()));
        all > looked
    }
}

/// The entries of `list`, which is in the order of its lines, whose line lies from `lo` to `hi`, both included.
fn on_lines(list: &[(f64, usize)], lo: f64, hi: f64) -> &[(f64, usize)] {
    let start = list.partition_point(|&(line, _)| line < lo);
    let end = list.partition_point(|&(line, _)| line <= hi);
    list.get(start..end).unwrap_or_default()
}
