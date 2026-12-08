//! **A drawing an edit allows can be saved as a `.diacraft` file**.
//!
//! The count that guards an edit ([`held`](super::held)) is of the memory the model holds, and it allows 1.5 GiB. A `.diacraft` save is held to what the open of its file is
//! charged, which is more than the count for the same drawing and has a smaller pool (960 MiB of model, and up to 1,344 MiB when the drawing has no pictures), to the pictures and
//! parts it may keep, to the bytes and items of one part, of the package and of one shape, and to the caps of the model (rows in a section, and the rest). So an edit could leave a
//! drawing that no save would write. No cheap figure says what a save refuses, and a second copy of the decoder's prices would drift from them: **the edit is judged by the save's
//! own check** ([`save_check_within`]), which makes every part, reads it as an open reads it and throws it away, and cheap figures of the drawing ([`save_figures`]) say when.
//!
//! **The figures** are never under what the save makes of a drawing ([`save_growth`] adds what each edit copies, with nothing taken away; a walk of the drawing whole is made when
//! the figures come near a cap, and once for a drawing not yet measured). While every figure is clear of its cap, no check is made.
//!
//! **When the check is made.** When a figure comes near: the charge past [`THRESHOLD_BYTES`], another past its cap less an eighth of it (the pictures and parts, and the count of the
//! package's parts, past the cap itself: they are counted exactly). The check is made within caps that leave the same eighth, and [`MARGIN_BYTES`] of the open's pool, and again only
//! when the figures have grown by as much ([`STEP_BYTES`] of the charge). An edit that follows another document than the last one checked (an undo, a redo) is judged afresh.
//!
//! **The caps of the model** (rows in a section, cells in a row, sections in a sheet, names, pages, styles, masters, definitions, shapes in a part and their depth) are read off what
//! the edit made, with no check: an edit that passes one is refused.
//!
//! **Which drawings.** Those whose Save writes a `.diacraft` file: a new drawing and one opened from a `.diacraft` file. A drawing opened from a file of another format keeps the
//! edit's own figure, and a Save As of it to `.diacraft` is refused in words when it does not fit.

use std::collections::VecDeque;
use std::sync::{Arc, Weak};

use diacraft_doc::Document;
use diacraft_sheetxml::model::{
    Broken, CodecError, OPEN_MODEL_BYTES, OPEN_POOL_BYTES, SaveCaps, SaveFigures, save_check_within, save_figures, save_growth,
};

use crate::file::{FileFormat, OpenFile};

/// **How many bytes an open is charged, at the most, for each byte of the figure's charge** ([`SaveFigures::charge`]), as measured and rounded up. The figure counts what the
/// count of memory counts, a shape, a text and a row in every place the file says them, a formula's parsed nodes and the strings a file says again. Measured on beast,
/// 2026-12-05, as the bytes a decode spends of its budget over the figure's charge: see `tests` of this module for the masters of every built-in stencil, the page duplicated, the
/// text copied and the formula of many terms. To measure again: find the least pool a [`save_check_within`] passes in, for two sizes of a drawing, and take the differences.
pub(crate) const CHARGE_PER_HELD: u64 = 4;

/// What the charge of the figures may grow after a check before the next is made: 16 MiB, so that the checks of a large drawing are far apart.
pub(crate) const STEP_BYTES: u64 = 16 << 20;

/// **The margin a step carries**: what a check leaves over of the open's pool, so that the edits of one step cannot take the drawing past it ([`STEP_BYTES`] at
/// [`CHARGE_PER_HELD`]: 64 MiB).
pub(crate) const MARGIN_BYTES: u64 = CHARGE_PER_HELD * STEP_BYTES;

/// **Below this nothing is checked** of the charge: 224 MiB. A drawing of this much, and one step more, is charged no more than the 960 MiB the open's pool has for the model
/// when pictures have taken the rest.
pub(crate) const THRESHOLD_BYTES: u64 = (OPEN_MODEL_BYTES - MARGIN_BYTES) / CHARGE_PER_HELD;

const _: () = assert!(CHARGE_PER_HELD * (THRESHOLD_BYTES + STEP_BYTES) <= OPEN_MODEL_BYTES, "a drawing that is not checked is one an open takes");
const _: () = assert!(MARGIN_BYTES < OPEN_POOL_BYTES, "the margin leaves a pool");

/// How many documents lately judged keep their figures, so that an edit after an undo walks only what it copied.
const KEPT: usize = 64;

/// The figures and caps the guard works by: the constants, which a test makes small to see what is done at them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Room {
    /// What the charge of the figures may be before anything is checked.
    pub threshold: u64,
    /// What the charge may grow after a check before the next.
    pub step: u64,
    /// What a check leaves over of the open's pool.
    pub margin: u64,
    /// The other caps of the save.
    pub caps: SaveCaps,
}

impl Default for Room {
    fn default() -> Room {
        Room { threshold: THRESHOLD_BYTES, step: STEP_BYTES, margin: MARGIN_BYTES, caps: SaveCaps::open() }
    }
}

/// What is left of a cap that is no pool: an eighth of it, which the figure may grow by after a check.
fn spare(cap: u64) -> u64 {
    cap / 8
}

fn near_cap(figure: u64, cap: u64) -> bool {
    figure > cap - spare(cap)
}

impl Room {
    /// Whether a figure is near enough to its cap that the save is asked.
    fn near(&self, f: &SaveFigures) -> bool {
        let c = &self.caps;
        f.charge > self.threshold
            || near_cap(f.part_bytes, c.part_bytes)
            || near_cap(f.package_bytes.saturating_add(f.blob_bytes), c.package_bytes)
            || near_cap(f.items, c.items)
            || near_cap(f.part_items, c.part_items)
            || near_cap(f.child_items, c.child_items)
            || near_cap(f.document_items, c.document_items)
            || f.blob_bytes > c.blob_bytes
            || f.parts.saturating_add(f.blobs) > c.parts
    }

    /// Whether a drawing of the figures `f` is within what the edits since a check of one of the figures `checked` may add.
    fn within(&self, f: &SaveFigures, checked: &SaveFigures) -> bool {
        let c = &self.caps;
        let grown = |f: u64, was: u64, by: u64| f <= was.saturating_add(by);
        grown(f.charge, checked.charge, self.step)
            && grown(f.part_bytes, checked.part_bytes, spare(c.part_bytes))
            && grown(f.package_bytes.saturating_add(f.blob_bytes), checked.package_bytes.saturating_add(checked.blob_bytes), spare(c.package_bytes))
            && grown(f.items, checked.items, spare(c.items))
            && grown(f.part_items, checked.part_items, spare(c.part_items))
            && grown(f.child_items, checked.child_items, spare(c.child_items))
            && grown(f.document_items, checked.document_items, spare(c.document_items))
            && f.blob_bytes <= checked.blob_bytes
            && f.parts.saturating_add(f.blobs) <= checked.parts.saturating_add(checked.blobs)
    }

    /// The caps a check is made within: what the edits of a step may add is left over.
    fn checked_caps(&self) -> SaveCaps {
        let c = self.caps;
        let less = |cap: u64| cap - spare(cap);
        SaveCaps {
            held_back: self.margin,
            part_bytes: less(c.part_bytes),
            package_bytes: less(c.package_bytes),
            items: less(c.items),
            part_items: less(c.part_items),
            child_items: less(c.child_items),
            document_items: less(c.document_items),
            ..c
        }
    }
}

/// What a document is judged to be, to keep for the edit after it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Verdict {
    figures: SaveFigures,
    /// The figures of the drawing the last check was made of, whose steps the edit's document is within.
    checked: Option<SaveFigures>,
}

/// The figures of the documents lately judged, and the check the last of them is within.
#[derive(Debug, Default)]
pub(crate) struct Judgements {
    kept: VecDeque<(Weak<Document>, SaveFigures)>,
    checked: Option<(Weak<Document>, SaveFigures)>,
}

fn is(held: &Weak<Document>, doc: &Arc<Document>) -> bool {
    std::ptr::eq(held.as_ptr(), Arc::as_ptr(doc))
}

impl Judgements {
    pub(crate) fn figures(&self, doc: &Arc<Document>) -> Option<SaveFigures> {
        self.kept.iter().rev().find(|(held, _)| is(held, doc)).map(|(_, figures)| *figures)
    }

    fn checked(&self, doc: &Arc<Document>) -> Option<SaveFigures> {
        self.checked.as_ref().filter(|(held, _)| is(held, doc)).map(|(_, figures)| *figures)
    }

    /// Keeps what an edit that was put in, which made `doc`, was judged to be.
    pub(crate) fn keep(&mut self, doc: &Arc<Document>, verdict: Verdict) {
        self.put(doc, verdict.figures);
        self.checked = verdict.checked.map(|figures| (Arc::downgrade(doc), figures));
    }

    fn put(&mut self, doc: &Arc<Document>, figures: SaveFigures) {
        while self.kept.len() >= KEPT {
            self.kept.pop_front();
        }
        self.kept.push_back((Arc::downgrade(doc), figures));
    }

    /// Goes over to the document `to` that was made from `from` with nothing added (a View or Snap & Glue setting).
    pub(crate) fn follow(&mut self, from: &Arc<Document>, to: &Arc<Document>) {
        if let Some(figures) = self.figures(from) {
            self.put(to, figures);
        }
        if let Some((held, _)) = self.checked.as_mut()
            && is(held, from)
        {
            *held = Arc::downgrade(to);
        }
    }
}

/// Whether a Save of a drawing that stands on `source` writes a `.diacraft` file: a new drawing, which has no file, or one made from a template, and a `.diacraft` file.
pub(crate) fn saves_as_diacraft(source: Option<&OpenFile>) -> bool {
    matches!(source.and_then(OpenFile::format), None | Some(FileFormat::Diacraft))
}

/// An edit, as the guard judges it: the document it started from and the one it made.
pub(crate) struct Judged<'a> {
    pub before: &'a Arc<Document>,
    pub next: &'a Document,
}

/// The edit is refused: the drawing it makes is one no `.diacraft` save would write.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// The save's check refuses it for its size: what, in the save's words.
    TooLarge(&'static str),
    /// It passes a cap of the model.
    PastCap(Broken),
}

/// The work a judgement made, which the tests count.
#[derive(Debug, Default)]
pub(crate) struct Work {
    /// Checks of the save made.
    pub checks: u64,
    /// Drawings measured whole.
    pub walks: u64,
}

/// **Whether a save has the memory it needs beside what the process holds**: `now` is what the process holds before the edit, `after` what it holds
/// once the edit is made, both as a save asks [`diacraft_native::Limits::for_save`]. The figure is the process's own ledger ([`crate::memory::held`]), which says what every other
/// open drawing, a stencil and this drawing's file hold, so that nothing of another drawing is walked. **An edit that takes a drawing a save has the room for to one it has not is
/// refused**, in the save's words, as the check of the guard refuses the edit that takes a drawing a save writes to one it does not. A drawing that has no room already is let be edited
/// (the count of the drawing moves by what an edit copies, and the step of the history that keeps what the edit started from is that, so that a count that is more is not a larger
/// drawing; the figure of the count still holds it), and the save says what it needs.
pub(crate) fn room_to_save(now: u64, after: u64) -> Result<(), Refused> {
    if after <= now {
        return Ok(());
    }
    // What it refuses for another reason is not this guard's: the save says it.
    match (diacraft_native::Limits::for_save(now), diacraft_native::Limits::for_save(after)) {
        (Ok(_), Err(diacraft_native::NativeError::TooLarge(what))) => Err(Refused::TooLarge(what)),
        _ => Ok(()),
    }
}

/// What the guard says of an edit: what to keep of the document it made, or the refusal. `enlarges` says whether the edit makes the drawing larger, and is asked only when a check has
/// failed.
pub(crate) fn judge(
    room: Room,
    memory: &Judgements,
    edit: &Judged<'_>,
    enlarges: impl FnOnce() -> bool,
    work: &mut Work,
) -> Result<Verdict, Refused> {
    let base = memory.figures(edit.before);
    let chain = memory.checked(edit.before);
    let mut whole = |doc: &Document| {
        work.walks = work.walks.saturating_add(1);
        save_figures(doc)
    };
    let kept = |figures: SaveFigures| Ok(Verdict { figures, checked: chain });
    if let Some(base) = base {
        let growth = save_growth(edit.before, edit.next);
        // A cap of the model that what the edit made passes is the edit's, unless the drawing before was past one.
        if let (Some(broken), None) = (growth.broken, base.broken) {
            return Err(Refused::PastCap(broken));
        }
        let bound = base.after(&growth);
        if !room.near(&bound) || chain.is_some_and(|checked| room.within(&bound, &checked)) {
            return kept(bound);
        }
    }
    let figures = whole(edit.next);
    if let Some(broken) = figures.broken
        && base.map_or_else(|| whole(edit.before).broken, |b| b.broken).is_none()
    {
        return Err(Refused::PastCap(broken));
    }
    if !room.near(&figures) || chain.is_some_and(|checked| room.within(&figures, &checked)) {
        return kept(figures);
    }
    // Whether the check, within `caps`, refuses `doc` for its size, and what it says. What it refuses for another reason is not this guard's: the save says it.
    let mut refused = |doc: &Document, caps: &SaveCaps| {
        work.checks = work.checks.saturating_add(1);
        match save_check_within(doc, caps) {
            Err(CodecError::Limit { what, .. }) => Some(what),
            _ => None,
        }
    };
    let Some(within) = refused(edit.next, &room.checked_caps()) else {
        return Ok(Verdict { figures, checked: Some(figures) });
    };
    // Within what is left over, or past the save. An edit that does not make the drawing larger is made, unless it is the one that takes a drawing a save writes to one it does not.
    if enlarges() {
        return Err(Refused::TooLarge(within));
    }
    if let Some(what) = refused(edit.next, &room.caps)
        && refused(edit.before, &room.caps).is_none()
    {
        return Err(Refused::TooLarge(what));
    }
    Ok(Verdict { figures, checked: None })
}
