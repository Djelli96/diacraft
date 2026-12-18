//! What the instances of library masters may take of the room of an open: the model they add, and the memory the finish works their values out in.
//!
//! A group master's figures are measured on a drawing of its own, with one instance and then a second: what the second adds is what each after the first adds. The finish works the pages
//! out one after another, so the page that asks the most counts beside the whole model, and past what the finish stops at (the evaluator's steps and its own memory) nothing is charged.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_calc::{Budget, EvalStats, Scope, commit_in, commit_scratch_estimate};
use diacraft_doc::{Cell, Document, Shape, ShapeType, Value};
use diacraft_sheetxml::model::held_bytes_of;

use super::alike::Alike;
use super::{KeptPaint, PAINT_CELLS, page_mut, paint_below};
use crate::stencil;

/// The `ID` of the second instance of a trial, past every `ID` the first and its members take.
const SECOND: u32 = 1_000_000;

/// What the instances of one master add: the first, and each after it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct InstanceCost {
    first_model: u64,
    each_model: u64,
    first_memo: u64,
    each_memo: u64,
    each_steps: u64,
}

impl InstanceCost {
    /// The bytes `n` instances add to the model.
    fn model_of(&self, n: u64) -> u64 {
        match n.checked_sub(1) {
            Some(after) => self.first_model.saturating_add(self.each_model.saturating_mul(after)),
            None => 0,
        }
    }

    /// The bytes of memo the working out of `n` instances of one page holds: no more than the instances the evaluator's steps are enough for.
    fn memo_of(&self, n: u64) -> u64 {
        let worked = n.min(Budget::DEFAULT_STEPS.checked_div(self.each_steps).unwrap_or(u64::MAX).max(1));
        match worked.checked_sub(1) {
            Some(after) => self.first_memo.saturating_add(self.each_memo.saturating_mul(after)),
            None => 0,
        }
    }
}

/// The room the open has for the masters and their instances, and what is taken of it: the model that was added, and the memo of each page.
#[derive(Debug)]
pub(super) struct Allowance {
    limit: u64,
    model: u64,
    memo: Vec<u64>,
}

impl Allowance {
    /// `limit` bytes for what the swap adds, beside the memo the pages of `doc` ask as they are.
    pub(super) fn new(doc: &Document, limit: u64) -> Self {
        let memo = doc.pages.iter().map(|page| commit_scratch_estimate(doc, Scope::Page(page.id))).collect();
        Self { limit, model: 0, memo }
    }

    /// Takes `master` bytes and the instances `on` each page of a master whose instances cost `cost` (`None` for one that is no group). `false`, with nothing taken, when they do
    /// not fit beside what was taken before.
    pub(super) fn take(&mut self, master: u64, cost: Option<&InstanceCost>, on: &BTreeMap<usize, u64>) -> bool {
        let all = on.values().fold(0_u64, |sum, n| sum.saturating_add(*n));
        let added = master.saturating_add(cost.map_or(0, |cost| cost.model_of(all)));
        let model = self.model.saturating_add(added);
        let mut memo = self.memo.clone();
        if let Some(cost) = cost {
            for (page, n) in on {
                if let Some(held) = memo.get_mut(*page) {
                    *held = held.saturating_add(cost.memo_of(*n)).min(Budget::DEFAULT_BYTES);
                }
            }
        }
        let peak = memo.iter().copied().max().unwrap_or(0);
        if model.saturating_add(peak) > self.limit {
            return false;
        }
        (self.model, self.memo) = (model, memo);
        true
    }
}

/// An instance of the master `id` of `trial` numbered `shape`, with its members, painted as the swap paints them.
fn add(trial: &mut Document, shape: u32, id: u32, kind: &ShapeType, parts: &KeptPaint, alike: &mut Alike) -> Option<()> {
    let page = trial.pages.get(0)?.id;
    let mut instance = Shape::new(shape);
    (instance.master, instance.kind) = (Some(id), kind.clone());
    page_mut(trial, 0)?.push_shape(Arc::new(instance));
    // A refusal leaves an instance without its members in the drawing too, which then cost nothing.
    stencil::attach_members(trial, page, shape, id, 0).ok();
    let at = crate::draw::page_index::find_shape(trial, page, shape)?;
    let paint: Vec<(&'static str, Cell)> =
        PAINT_CELLS.into_iter().filter_map(|name| Some((name, Cell::constant(Value::from_number(1.0)?)))).collect();
    let part = page_mut(trial, 0)?;
    let slot = super::navigate(&mut part.shapes, &at.path)?;
    paint_below(&mut Arc::make_mut(slot).children, &paint, parts, 0);
    alike.share(&mut Arc::make_mut(slot).children, id);
    Some(())
}

/// What working out the first page of `doc` takes, as the finish works it out.
fn work_out(doc: &mut Document) -> Option<EvalStats> {
    let page = doc.pages.get(0)?.id;
    Some(commit_in(doc, &Budget::default(), crate::measure::eval_options(), Scope::Page(page)).stats)
}

/// What the instances of the group master `id` of `trial`, a drawing made for the count that holds only the master, add.
pub(super) fn measure(trial: &mut Document, id: u32, kind: &ShapeType, parts: &KeptPaint) -> Option<InstanceCost> {
    let mut alike = Alike::default();
    let before = held_bytes_of([&*trial], u64::MAX);
    add(trial, 1, id, kind, parts, &mut alike)?;
    let one = work_out(trial)?;
    let after_one = held_bytes_of([&*trial], u64::MAX);
    add(trial, SECOND, id, kind, parts, &mut alike)?;
    let two = work_out(trial)?;
    let after_two = held_bytes_of([&*trial], u64::MAX);
    Some(InstanceCost {
        first_model: after_one.saturating_sub(before),
        each_model: after_two.saturating_sub(after_one),
        first_memo: one.bytes_peak,
        each_memo: two.bytes_peak.saturating_sub(one.bytes_peak),
        each_steps: two.steps.saturating_sub(one.steps),
    })
}

#[cfg(test)]
mod tests;
