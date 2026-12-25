//! Which boxes of a set share a point, found by a sweep over them from their left edges, so that the work grows with the pairs that touch and not with all the pairs there are.

use diacraft_geom::kurbo::Rect;
use diacraft_sort::SharedSort as _;

use super::super::outline::RowBudget;

/// The boxes the sweep is in, as a tree over their places in the order of their tops: each node holds the lowest edge (`y1`, the greatest) of the boxes below it.
struct Held {
    /// The leaves, a power of two.
    leaves: usize,
    /// `lowest[1]` is the root and `lowest[leaves + k]` the leaf of place `k`. A node with no box below it holds −∞.
    lowest: Vec<f64>,
}

impl Held {
    fn new(boxes: usize) -> Held {
        let leaves = boxes.next_power_of_two();
        Held { leaves, lowest: vec![f64::NEG_INFINITY; leaves.saturating_mul(2)] }
    }

    /// Puts `y1` on the leaf of `place`, and the lowest edge of each node above it. Each node is paid for.
    fn set(&mut self, place: usize, y1: f64, budget: &RowBudget) -> Option<()> {
        let mut node = self.leaves.saturating_add(place);
        *self.lowest.get_mut(node)? = y1;
        while node > 1 {
            budget.take_path(1)?;
            node /= 2;
            let below = |child: usize| self.lowest.get(child).copied().unwrap_or(f64::NEG_INFINITY);
            let lowest = below(node.saturating_mul(2)).max(below(node.saturating_mul(2).saturating_add(1)));
            *self.lowest.get_mut(node)? = lowest;
        }
        Some(())
    }

    /// The places below `end` whose box reaches down to `y0` or past it, to `out`. Each node looked at is paid for.
    fn reaching(&self, end: usize, y0: f64, out: &mut Vec<usize>, budget: &RowBudget) -> Option<()> {
        // A node, the first place below it, and how many places it has below it.
        let mut waiting = vec![(1_usize, 0_usize, self.leaves)];
        while let Some((node, first, count)) = waiting.pop() {
            budget.take_path(1)?;
            if first >= end || self.lowest.get(node).is_none_or(|lowest| *lowest < y0) {
                continue;
            }
            if count == 1 {
                out.push(first);
                continue;
            }
            let half = count / 2;
            waiting.push((node.saturating_mul(2), first, half));
            waiting.push((node.saturating_mul(2).saturating_add(1), first.saturating_add(half), half));
        }
        Some(())
    }
}

/// Calls `pair` with the places `(i, j)`, `i < j`, of every two of `boxes` that share a point, in no order the caller may rely on. The search and each pair are paid for; `None` when
/// the budget is spent or `pair` says so.
pub(super) fn for_each_touching(boxes: &[Rect], budget: &RowBudget, mut pair: impl FnMut(usize, usize) -> Option<()>) -> Option<()> {
    if boxes.len() < 2 {
        return Some(());
    }
    budget.take_path(boxes.len())?;
    let of = |k: usize| boxes.get(k).copied().unwrap_or(Rect::ZERO);
    let ordered = |key: fn(&Rect) -> f64| {
        let mut order: Vec<usize> = (0..boxes.len()).collect();
        order.shared_sort_by(|a, b| key(&of(*a)).total_cmp(&key(&of(*b))));
        order
    };
    let (by_left, by_top, by_right) = (ordered(|r| r.x0), ordered(|r| r.y0), ordered(|r| r.x1));
    let mut place = vec![0_usize; boxes.len()];
    for (at, &k) in by_top.iter().enumerate() {
        *place.get_mut(k)? = at;
    }
    let mut held = Held::new(boxes.len());
    let mut left_behind = 0;
    let mut reached = Vec::new();
    for &new in &by_left {
        let this = of(new);
        // A box whose right edge is left of this one's left edge was put in, and is left.
        while let Some(&old) = by_right.get(left_behind).filter(|old| of(**old).x1 < this.x0) {
            held.set(*place.get(old)?, f64::NEG_INFINITY, budget)?;
            left_behind += 1;
        }
        reached.clear();
        let end = by_top.partition_point(|&k| of(k).y0 <= this.y1);
        held.reaching(end, this.y0, &mut reached, budget)?;
        for &at in &reached {
            let old = *by_top.get(at)?;
            budget.take_path(1)?;
            pair(old.min(new), old.max(new))?;
        }
        held.set(*place.get(new)?, this.y1, budget)?;
    }
    Some(())
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/copy/diagram_copy/holes/touching/tests.rs"]
mod tests;
