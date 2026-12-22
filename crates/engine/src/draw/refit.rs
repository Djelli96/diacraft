//! A group's frame after an edit of its members.
//!
//! `shape.group` makes a group whose frame is the box that holds its members, and a drawing read from a `.odg` has its groups framed so
//! (ODF gives a group no frame, and the reader makes it from the members). An edit of a member left that frame as it was, so the
//! session's group went on being the box of the members *as they were*: its selection box was the old one, a move of the group took it from there, and
//! a new group saved to a `.odg` was refused ("a new group whose frame is not the box of its members"). Reading the saved file again gave the frame
//! the session ought to have had.
//!
//! **A group fits its members, as the reference application does.** That application recalculates a group's selection rectangle when its members change,
//! unless the group's `LockCalcWH` is set (its documented meaning): so the refit is the default for every group, and a group with `LockCalcWH` set is left as it is.
//! A margin someone gave a group (a frame wider than its members) is lost once the members fill the frame by an edit; that is accepted.
//!
//! **The rule.** After an edit, every group any of whose members the edit changed (a cell written, a member added or taken away, at any depth) that
//! **was the box of its members before the edit** is that box again: its `Width` and `Height` are the box's, its pin is the middle of the box and its
//! `LocPinX` and `LocPinY` half the size, and the members stay where they are on the page: their cells are carried into the new frame by a move of
//! minus the box's lower-left corner in the group's frame (as `shape.group` does), a member's tie to the group's size
//! is written again for the group's new size, so that the member keeps its own, and **the group's own constant content** (the constant
//! points of its `Geometry` rows, its `TxtPinX` and `TxtPinY`, the `X` and `Y` of its `Connection` and `Control` rows) is moved by the same amount, so that it
//! stays where it was on the page (a formula cell, which follows `Width` and `Height`, is left as it is: **an assumption to check**; one constant is not moved,
//! the 0 across a side of a `Connection` point whose other coordinate holds a formula, so that the point stays on that side of the new frame).
//! A turned or flipped group
//! is refitted the same way: the box is in the group's own frame, and the new pin is where the group's pose carries the middle of the new box. Groups are taken
//! innermost first, so that a group holding a group sees its member's new frame. **The box is one rule: a one-dimensional member counts by its two ends and
//! nothing else** (`group::parent_points`), here, in the gate that tells whether a group was the box, in `shape.group` and in the `.odg` writer, so that the session's
//! frame is the one a reopen gives. The connectors glued to a group whose frame moved are **routed again** ([`super::settle::route_after_within`]), at most
//! [`MAX_REROUTED`] tries for the whole edit (a try that comes back as no route is a try); the others are said.
//!
//! **What is left alone** (the cells always win; none of these is reported):
//! * a group whose frame was **not** the box of its members before the edit (a frame a file chose, or one a person set), so a frame is kept up and never
//!   imposed (`tests/it/group_frame.rs`);
//! * a group with `LockCalcWH` set;
//! * a group none of whose members changed: its own cells were edited (a move, a turn, a flip, a size) and its frame is what the edit made it;
//! * a group the edit gave another size with every member where it was on the page (`shape.update_alignment_box` fits the group's own paths too);
//! * a group whose `Width`, `Height`, `PinX` or `PinY` has a formula, or whose `LocPinX` or `LocPinY` has one that is not half of the size, and a group
//!   with a member whose pin has a formula of its own that is no tie to the group (a formula is data, as it is for [`super::nested`]), or a connector
//!   member with an end that is not glued and has one;
//! * a group with no member left, and a box that is not a number or is past [`super::MAX_COORD`].
//!
//! **What is left as it was, and said (revised).** A group the rule asks to refit that cannot be: it has more members than what is left of
//! [`MAX_REFIT_MEMBERS`] for the edit (a file's group of 175,000 members is not rewritten for the edit of one of them), its own points are more than what is left of
//! [`MAX_OWN_POINT_ROWS`] for the edit (counted before a row is read: a row weighs the points it holds), the refit of the group **failed** (a cell a `GUARD` protects, a number that cannot be written, a connector that cannot be routed), or the
//! evaluator's budget for the edit (`calc::Budget`, shared by the pages) does not cover the commit of the page's refits (the page's groups are then kept whole or
//! not at all). The edit stands and the group keeps the frame it had, **and the command's answer lists it** (`groups_left`: the page, the group's `ID` and why;
//! `groups_left_unlisted` counts the ones past the first [`MAX_LEFT_LISTED`]). **A group the session made and the file has never held is left and said as any other is**
//! (the edit was refused before, in words, because the `.odg` writer refused such a group at every save while its frame was not its members' box:
//! the writer writes a group whose frame is not the box as its members, and says so in a note, so that reason is gone and the refusal only stopped the edit; and a group of
//! the file that is left and then saved is told in the same way). **There is no cap on the groups an edit changes**
//! (a cap of 10,000 was reached by a move of 4,096 members each in three groups): each group the rule applies to reads at least one member of
//! the [`MAX_REFIT_MEMBERS`] an edit may read, so the allowance bounds the groups written, and the walk keeps no list of them. **Every cap is one for the edit, summed
//! over its groups and its pages** ([`Allowance`]): a cap for each group would be a cap times the number of groups (the second scan's). What is said is
//! kept to [`MAX_LEFT_LISTED`] entries as it is said, the others only counted.
//!
//! **Where.** `Session::edit_if` calls [`refit_groups`] once on the document an edit made, with the document as it was: every edit of every command, and
//! so undo and redo (they restore documents) hold the group and its members in one step. Which groups changed is found by comparing the two documents'
//! lists of shapes by the pointer each shape is behind, so an edit that touches no member of a group costs a walk of the changed lists and nothing
//! more; a list whose length changed is matched by `ID`. A member counts as changed for its group only when a cell that gives its box differs (a pin, a size,
//! a turn, a flip, the ends of a line, the rows of its geometry): a new colour or a new text that leaves the size as it was refits nothing.
//!
//! **What it costs** (counted by the tests of this file, and measured by the ignored timing test of `tests/it/group_frame.rs`). A group the walk names costs a
//! pass over its members twice (the box it had, and the box it has): no more than the shapes of the page, each group looked at once, the groups at most
//! [`MAX_SHAPE_DEPTH`] deep. The glued ends of the page are found **once for the page**, in one pass over its `Connect` rows. Each refit gives its group's frame
//! and its members' cells the numbers they are to have **as it goes** (a group holding a group reads its member's new frame at once), and the cells that read them
//! are **worked out in one commit for the page**, within one budget for the whole edit; only the cells the refit wrote are listed for it (a translation leaves the
//! other pose cells as they were: listing all seven was 60% of the commit). **The most work, measured on beast (2026-11-20, load 31 to 35, a group of small
//! rectangles read from a `.odg`):** a member moved out past the group's left edge, which lifts every member, takes 0.19 to 0.32 s with 5,000 members and **0.5 s
//! with 10,000** (the refit 0.41 to 0.45 s of it: the two boxes 0.11 s, the lift 0.11 s, the commit 0.14 to 0.17 s, which is the page's dependency index, 42 steps
//! for each of 10,000 cells), against 26 to 50 ms for a shape in no group, and **1.2 to 1.4 s with 20,000**: so the allowance of an edit is **10,000 members**, which
//! keeps one edit under about a second. The history is kept in bytes ([`crate::history::History`]) so that moves like that do not pile up.
    Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, MAX_SHAPE_DEPTH, Owner, Page, Shape, ShapeList, ShapeRef, Sheet, SheetRef, Value,
    WriteOrigin,
};

use super::arrange::{Rect, SAME_PLACE};
use super::group::parent_points;
use super::lift::{Affine, Lift, frame_cells, lift};
use super::nested::{retie, ties_to};
use super::read::{Pose, Reader};
use super::route::P;
use super::settle::{Rerouted, Routing, route_after_within, settle_kept_within};
use super::{MAX_COORD, Problem, write_length};
/// The most members whose boxes one edit's refits read: 10,000, the larger of the members a group had and has counted for each group the edit changed. A group
/// of more members than what is left of it is **left as it was, and said**: a file may hold a group of 175,000 members (the tests of `odg_hold.rs` do), and
/// rewriting every member of it for each edit of one costs the memory of a whole write and a time the module's words measure (1.2 to 1.4 s at 20,000 members,
/// 0.5 s at 10,000).
pub const MAX_REFIT_MEMBERS: usize = 10_000;

/// The most groups left as they were (and connectors not routed again) that an answer lists one by one: the others are counted.
pub const MAX_LEFT_LISTED: usize = 100;
pub const MAX_OWN_POINT_ROWS: usize = 20_000;
struct Allowance {
    members: usize,
    own_points: usize,
    rerouted: usize,
}

impl Allowance {
    fn new() -> Allowance {
    fn group(page: u32, id: u32, why: String) -> Left {
        Left { page, id, kind: "group", why }
    }

    fn connector(page: u32, id: u32, why: String) -> Left {
    /// A connector routed without going round other shapes, since the edit's routing work ran out ([`super::MAX_WORK_PER_EDIT`]).
    pub(super) fn not_around(page: u32, id: u32) -> Left {
    /// A connector a plain edit (a move, a resize, a new connector) did not route again, past the tries of the edit ([`super::MAX_ROUTED_PER_EDIT`]).
    pub(super) fn not_routed(page: u32, id: u32) -> Left {
                super::MAX_ROUTED_PER_EDIT
            ),
        }
    }
}

pub struct Refit {
// What a call costs, for the tests that hold it to a count. Not kept outside tests: one step for each group looked at and each member whose box is read; the
// `Connect` rows passed over to find the glued ends; the commits made; and the evaluator's steps they took.
#[cfg(test)]
thread_local! {
    pub(crate) static WORK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(crate) static CONNECTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(crate) static COMMITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(crate) static STEPS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    pub(crate) static OWN_POINTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Makes the next group's refit fail, for the test of what a failure comes to.
    pub(crate) static FAIL_NEXT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn note_work(n: usize) {
    WORK.with(|w| w.set(w.get().saturating_add(n)));
}

#[cfg(not(test))]
fn note_work(_: usize) {}

#[cfg(test)]
fn note_commit(connects_passed: usize, steps: u64) {
    CONNECTS.with(|c| c.set(c.get().saturating_add(connects_passed)));
    COMMITS.with(|c| c.set(c.get().saturating_add(1)));
    STEPS.with(|c| c.set(c.get().saturating_add(steps)));
}

#[cfg(not(test))]
fn note_commit(_: usize, _: u64) {}
    if super::page_index::grew_at_end(old, new) {
/// Whether `text` holds `needle` in any case, without a copy.
fn contains_ci(text: &str, needle: &str) -> bool {
/// Whether `formula` is `<of>*0.5`, the half the reader and `shape.group` give a local pin.
fn is_half_of(formula: &str, of: &str) -> bool {
struct Frame {
    size: P,
    pose: Pose,
}

impl Frame {
    fn of(reader: &Reader<'_>, sheet: &SheetRef) -> Frame {
    fn is_the_box(&self, rect: &Rect) -> bool {
pub(super) fn can_be_carried(reader: &Reader<'_>, member: &ShapeRef, group_id: u32, glued: &HashSet<(u32, bool)>, id: u32) -> bool {
/// Whether the formula is a tie to the group `group_id` (the form [`super::nested`] writes).
pub(super) fn glued_on(doc: &Document, page: u32) -> (HashSet<(u32, bool)>, usize) {
    #[cfg(test)]
    OWN_POINTS.with(|c| c.set(c.get().saturating_add(wanted.len())));
    // A group whose `LockCalcWH` is set keeps the frame it has: the reference application's own cell for "do not recalculate this group's size".
    if Reader::new(doc).number(&group, "LockCalcWH") != 0.0 {
        return Ok(Outcome::Skipped);
    }
    // A group of more members than what is left of the edit's allowance is left as it was, and said.
    let reads = was.children.len().max(members);
        return Ok(Outcome::Left { group: group_id, why });
    }
    allowance.members -= reads;
    // The frame the group had was the box of the members it had.
    {
        let reader = Reader::new(before);
        let Some(rect) = members_box(&reader, &was_at, was.children.len()) else { return Ok(Outcome::Skipped) };
        if !Frame::of(&reader, &SheetRef::Shape(was_at.clone())).is_the_box(&rect) {
            return Ok(Outcome::Skipped);
        }
    }
    // An edit that gave the group its frame and left every member where it was on the page made that frame on purpose.
    if reframed_in_place(&Reader::new(before), &was_at, &Reader::new(doc), &at, members, was.children.len()) {
        return Ok(Outcome::Skipped);
    }
    // The box the members have now, and whether the group's cells and the members' are ones a refit may write.
    let member_refs: Vec<ShapeRef> = (0..members).filter_map(|k| u32::try_from(k).ok().map(|k| at.child(k))).collect();
            return Ok(Outcome::Skipped);
        }
        let Some(rect) = members_box(&reader, &at, members) else { return Ok(Outcome::Skipped) };
        return Ok(Outcome::Skipped);
    // The group's own points are carried with the members, a write for each cell: a group of more rows than what is left of the edit's allowance is left as it was,
    // before a row is read, and one whose rows weigh more than what is left (a row of three points counts for three) is left as it was before a cell is written.
    if moved {
            return Ok(Outcome::Left {
            return Ok(Outcome::Left {
    #[cfg(test)]
    if FAIL_NEXT.with(|c| c.replace(false)) {
    let local_pin = (size.0 / 2.0, size.1 / 2.0);
    let wants: [(&'static str, f64, f64, bool); 6] = [
        ("Width", frame.size.0, size.0, true),
        ("Height", frame.size.1, size.1, true),
        ("PinX", frame.pose.pin.0, pin.0, true),
        ("PinY", frame.pose.pin.1, pin.1, true),
        ("LocPinX", frame.pose.loc.0, local_pin.0, constant_pin[0]),
        ("LocPinY", frame.pose.loc.1, local_pin.1, constant_pin[1]),
    // A pin given by `Width*0.5` keeps its formula and gets its number, as a glued end does in a carry: a group round this one reads it before the commit.
    if !moved && writes.is_empty() && !stale.iter().any(|s| *s) {
        return Ok(Outcome::Skipped);
    }
    // The work, on a copy.
    let mut trial = Document::clone(doc);
    let ties = ties_to(&trial, group_id, &member_refs);
            .zip(now.children.iter())
    for (name, value) in &writes {
        write_length(&mut trial, &group, name, *value)?;
    }
    // The size as the cells hold it (a cell holds nine places): half of it is what `Width*0.5` gives, and the factor of a tie is over it.
    let held = {
        let reader = Reader::new(&trial);
        (reader.number(&group, "Width"), reader.number(&group, "Height"))
    };
    // Written as the evaluator writes a result: the shortest text that reads back as the number, so that the commit finds nothing to change in it.
    retie(&mut trial, group_id, &ties, held)?;
    // The group's own constant points stay where they were on the page.
    let own = if moved { carry_own_points(&mut trial, &group, (-rect.x0, -rect.y0))? } else { Vec::new() };
    // The members' cells are worked out only when they were carried; a tie is written with the number it holds, and a group's size is a cell of the group.
    let carried: Vec<(u32, ShapeRef)> = if moved { now.children.iter().map(|m| m.id).zip(member_refs.iter().cloned()).collect() } else { Vec::new() };
    let mut changed = member_changes(&trial, &carried, &written);
    *doc = trial;
pub fn refit_groups(before: &Document, doc: &mut Document) -> Result<Refit, Problem> {
    refit_within(before, doc, Budget::DEFAULT_STEPS)
fn refit_within(before: &Document, doc: &mut Document, mut steps: u64) -> Result<Refit, Problem> {
    let _call = super::settle::CallScope::enter();
    Ok(report)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        refit_within(before, after, steps).unwrap().written
    fn grouped(n: u32) -> (Document, Vec<u32>, u32) {
        WORK.with(|w| w.set(0));
        assert_eq!((written, WORK.with(|w| w.get())), (0, 0));
        WORK.with(|w| w.set(0));
        WORK.with(|w| w.get())
        WORK.with(|w| w.set(0));
        assert_eq!(WORK.with(|w| w.get()), 61 * 5, "two members, twice, and the group, at each level");
        WORK.with(|w| w.set(0));
        let (written, after) = edited(&doc, |d| put(d, ids[0], "FillForegnd", constant("5")));
        assert_eq!((written, WORK.with(|w| w.get())), (0, 0), "a cell that gives no box is no reason to read the boxes");
        for (text, written) in [
            (format!("Sheet.{group}!Width*0.5"), 1),
            (format!("Sheet.{}!Width*0.5", group + 1), 0),
            ("1.25".to_owned(), 0),
            ("GUARD(1)".to_owned(), 0),
        ] {
        for (glued, on, written) in [
            (false, "", 1),
            (false, "BeginX", 0),
            (false, "BeginY", 0),
            (false, "EndX", 0),
            (true, "BeginX", 1),
            (true, "BeginY", 1),
            (true, "EndX", 0),
        ] {
}

/// What an edit that changes the members of many groups costs (the review's worst case: a member nested a hundred and ninety deep, a thousand sibling groups,
mod cost {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    fn refitted(before: &Document, after: &mut Document) -> Counted {
        WORK.with(|c| c.set(0));
        CONNECTS.with(|c| c.set(0));
        COMMITS.with(|c| c.set(0));
        STEPS.with(|c| c.set(0));
        let written = refit_n(before, after);
        Counted {
            work: WORK.with(|c| c.get()),
            connects: CONNECTS.with(|c| c.get()),
            commits: COMMITS.with(|c| c.get()),
            steps: STEPS.with(|c| c.get()),
            written,
        }
    }

    /// The worst case the review names, and its yardstick: the same page with one sibling's leaf moved out.
    /// The review's input for the cap: `chains` chains of three groups, one in the other, round two leaves each (the leaves are `10_000 + 10 * k` and `+ 1`).
        COMMITS.with(|c| c.set(0));
        assert_eq!(COMMITS.with(|c| c.get()), 1);
        COMMITS.with(|c| c.set(0));
        let report = refit_within(&before, &mut starved, 1).unwrap();
        assert_eq!(COMMITS.with(|c| c.get()), 0);
        STEPS.with(|c| c.set(0));
        let both = STEPS.with(|c| c.get());
        STEPS.with(|c| c.set(0));
        assert_eq!(refit_n(&before, &mut moved_out(&[(2, 10)])), 1);
        let small_alone = STEPS.with(|c| c.get());
    /// The real time of the worst case beside the yardstick's, for a person to read: not run by the gate (a test does not assert how long it takes).
    #[test]
    #[ignore = "real time: run by hand with --ignored --nocapture"]
    fn the_worst_case_takes_no_more_than_a_few_times_the_yardstick_for_each_group() {
        let before = crowded(DEEPEST, 1_000, 1_500);
        let everything: Vec<u32> = std::iter::once(CHAIN_LEAF).chain((0..1_000).map(sibling_leaf)).collect();
        let mut all = leaves_moved_out(&before, &everything);
        let mut one = leaves_moved_out(&before, &[sibling_leaf(0)]);
        let started = std::time::Instant::now();
        refit_groups(&before, &mut one).unwrap();
        let one_group = started.elapsed();
        let started = std::time::Instant::now();
        refit_groups(&before, &mut all).unwrap();
        let worst = started.elapsed();
        let groups = u32::try_from(DEEPEST + 1_000).unwrap();
        eprintln!("one group {one_group:?}, {groups} groups {worst:?}: {:?} for each group beside {one_group:?}", worst / groups);
        assert!(
            worst < one_group * groups * 3 + std::time::Duration::from_secs(1),
            "the worst case is not linear in the groups: {worst:?} against {one_group:?}"
        );
    }
}

/// The findings of the review and of the scan on the refit: a group's own points, the work of the walks and the routing, each counted.
#[cfg(test)]
mod findings {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        OWN_POINTS.with(|c| c.set(0));
        assert_eq!(OWN_POINTS.with(|c| c.get()), 2 * rows, "the writes of the edit are bounded by its allowance, not by the groups");
        assert_eq!(OWN_POINTS.with(|c| c.get()), 0, "not a cell written");
        OWN_POINTS.with(|c| c.set(0));
        assert_eq!(OWN_POINTS.with(|c| c.get()), 2 * MAX_OWN_POINT_ROWS, "an `X` and a `Y` of each row, one write each");
        assert_eq!(OWN_POINTS.with(|c| c.get()), 0, "not a row read, not a cell written");
        assert_eq!(OWN_POINTS.with(|c| c.get()), 0, "not a row read, not a cell written");
        assert_eq!((report.written, OWN_POINTS.with(|c| c.get())), (0, 0));
        COMMITS.with(|c| c.set(0));
        STEPS.with(|c| c.set(0));
        crate::draw::settle::ROUTED.with(|c| c.set(0));
        assert_eq!(
            crate::draw::settle::ROUTED.with(|c| c.get()),
            MAX_REROUTED,
            "the work of the routing is bounded by the count, not by the connectors"
        );
        assert!(
            report.left.iter().all(|l| l.kind == "connector" && l.why.contains("not routed again") && l.id >= 50_000),
            "{:?}",
            report.left.first()
        );
        // One commit, and the steps it took are about 240 for each connector (measured: 1,190,469 for 5,001), far under the budget of 20 million.
        assert_eq!(COMMITS.with(|c| c.get()), 1);
        assert!(STEPS.with(|c| c.get()) <= 300 * u64::from(connectors) + 100_000, "{} steps", STEPS.with(|c| c.get()));
        STEPS.with(|c| c.set(0));
        let mut whole = made();
        assert_eq!(refit_within(&before, &mut whole, Budget::DEFAULT_STEPS).unwrap().written, 1);
        let commit = STEPS.with(|c| c.get());
        let report = refit_within(&before, &mut short, commit + 1).unwrap();
        assert_eq!(
            connectors_said,
            connectors as usize + 1,
            "every connector the routing did not make is said: the clones and the one the command made"
        );
        crate::draw::settle::ATTEMPTED.with(|c| c.set(0));
        crate::draw::settle::ROUTED.with(|c| c.set(0));
        (crate::draw::settle::ATTEMPTED.with(|c| c.get()), crate::draw::settle::ROUTED.with(|c| c.get()), report)
        // is a try as a routing is: the most are tested, and every other one keeps its route and is said. (The tests were made outside the limit.)
        // A route that is not made again follows its ends square, and the refit moved the ends: each one tried is followed and written, none is
        crate::draw::settle::ATTEMPTED.with(|c| c.set(0));
        crate::draw::settle::ROUTED.with(|c| c.set(0));
        let (attempted, routed) = (crate::draw::settle::ATTEMPTED.with(|c| c.get()), crate::draw::settle::ROUTED.with(|c| c.get()));
        crate::draw::settle::ATTEMPTED.with(|c| c.set(0));
        assert_eq!(crate::draw::settle::ATTEMPTED.with(|c| c.get()), MAX_REROUTED);
        assert_eq!(OWN_POINTS.with(|c| c.get()), 6, "an `X` and a `Y` of each of the three rows of the live section");
        let report = refit_within(&before, &mut after, 1).unwrap();
        COMMITS.with(|c| c.set(0));
        let report = refit_groups(&before, &mut after).unwrap();
        assert_eq!((report.written, report.left.len(), COMMITS.with(|c| c.get())), (0, 0, 0));
        FAIL_NEXT.with(|c| c.set(true));
}
