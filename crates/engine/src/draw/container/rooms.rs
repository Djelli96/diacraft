//! The room each container leaves for its members: the box less the heading's strip and the margin, as the dynamic grid inside a container reads it.
//!
//! One read of a page's containers, charged to the container budget ([`super::page::Work`]). A container gives a room when it takes members by a drop or a move (a list, a lane, a phase
//! and a frame of lanes lay their items out themselves and give none), is not locked or on a locked layer, has ties DiaCraft can read and is not turned or flipped. Boxes are in paper
//! inches, y up; the strip and the margin are the container's own settings (`settings.rs`).

use diacraft_doc::Document;

use super::lists::{Role, role};
use super::page::{Page, Rect};
use super::settings::Settings;
use crate::draw::Problem;
use crate::snap::Rect as Inches;
use crate::stencil::container::Side;

/// The most containers a read keeps: the rest are counted in [`Rooms::left_out`].
pub const MAX_ROOMS: usize = 2_048;

/// One container: its box, the room it leaves for members, and where it stands among the others.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    /// The container's `ID`.
    pub id: u32,
    /// The container's box, in paper inches.
    pub outer: Inches,
    /// The room for members, in paper inches; `None` when the heading and the margins leave none.
    pub inner: Option<Inches>,
    /// The containers this one is directly in (its ties), at most a few: what a walk up from it follows.
    pub parents: Vec<u32>,
}

/// The containers of a page that give a room, in the page's order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rooms {
    pub list: Vec<Room>,
    /// How many containers past [`MAX_ROOMS`] were not kept.
    pub left_out: usize,
}

/// The heading's strip in drawing units on the side the heading is on: an older style's band, or a design's share of the box's depth and its extra length.
fn strip(settings: &Settings, outer: Rect) -> f64 {
    let Some(design) = settings.design else { return settings.band };
    let depth = match settings.heading {
        Side::Top | Side::Bottom => outer.height(),
        Side::Left | Side::Right => outer.width(),
    };
    design.band.0.clamp(0.0, 0.9) * depth + design.band.1 * settings.unit
}

/// The room inside `outer`: less the strip on the heading's side, then the margin on every side; `None` when nothing is left or a number is not finite.
fn inner_of(outer: Rect, settings: &Settings) -> Option<Rect> {
    let strip = strip(settings, outer);
    let mut r = outer;
    match settings.heading {
        Side::Top => r.y1 -= strip,
        Side::Bottom => r.y0 += strip,
        Side::Left => r.x0 += strip,
        Side::Right => r.x1 -= strip,
    }
    let m = settings.margin;
    let r = Rect { x0: r.x0 + m, y0: r.y0 + m, x1: r.x1 - m, y1: r.y1 - m };
    (r.x0.is_finite() && r.y0.is_finite() && r.x1.is_finite() && r.y1.is_finite() && r.x1 > r.x0 && r.y1 > r.y0).then_some(r)
}

fn inches(r: Rect, k: f64) -> Inches {
    Inches { x0: r.x0 / k, y0: r.y0 / k, x1: r.x1 / k, y1: r.y1 / k }
}

/// Reads the rooms of page `page` of `doc`: one walk of its containers. A page that is not there, or a budget that is spent, is an error.
pub fn read_rooms(doc: &Document, page: u32) -> Result<Rooms, Problem> {
    let p = Page::read(doc, page)?;
    let k = p.k;
    let mut out = Rooms::default();
    if !(k.is_finite() && k > 0.0) {
        return Ok(out);
    }
    for id in p.containers.iter().copied() {
        if !p.takes_members(id)? || role(&p, id)? != Role::Other {
            continue;
        }
        let cand = p.candidate(id)?;
        let (true, true, false, Some(rect)) = (cand.takes, cand.usable, cand.locked || cand.on_locked_layer, cand.rect) else { continue };
        if p.sheet(id).is_some_and(|sheet| p.reader.pose(&sheet).is_turned_or_flipped()) {
            continue;
        }
        if out.list.len() >= MAX_ROOMS {
            out.left_out += 1;
            continue;
        }
        let settings = Settings::read(&p, id)?;
        out.list.push(Room { id, outer: inches(rect, k), inner: inner_of(rect, &settings).map(|r| inches(r, k)), parents: p.containers_of(id)? });
    }
    Ok(out)
}
