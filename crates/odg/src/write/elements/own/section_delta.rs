//! What of a shape's sections the extension carries when a save writes a change of them.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

use diacraft_doc::{Section, SectionKey, Sheet};

use super::{Followed, ROUTE_SECTION, Tier2Delta, ends, frame_number, section_same_to_save};
use crate::read::Affine;

/// How far a row of a line's first path may stand from its end, in inches, and be at it: the rows and the frame's cells a route writes are kept to nine places.
const AT_AN_END: f64 = 1.0e-6;

/// The key of a section, as an attribute of the extension names it.
type Key<'a> = (&'a str, Option<u32>);

/// Puts into `delta` the `Geometry` sections of `new` beside a connector's route (its first section, which the save compares and writes apart) that are not those of `old`
/// ([`section_delta_into`]).
pub(crate) fn beside_route_into(old: &Sheet, new: &Sheet, delta: &mut Tier2Delta, steps: &mut u64) {
    let beside = |sheet: &Sheet| -> Vec<Arc<Section>> {
        sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry" && s.ix != Some(ROUTE_SECTION)).cloned().collect()
    };
    section_delta_into(&beside(old), &beside(new), Followed::of_shape(new, steps), delta, steps);
}

/// Whether the first path of the line of `sheet` is what a `draw:line` draws from its two ends alone: a move to its begin and a line to its end, in the frame its cells give. Such a
/// line's paths ride in DiaCraft's data whole; a first path of any other form is an outline the element cannot draw.
pub(crate) fn draws_its_ends(sheet: &Sheet) -> bool {
    let Some(path) = sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(ROUTE_SECTION)) else { return false };
    let (Some(first), Some(second)) = (path.rows.first(), path.rows.get(1)) else { return false };
    let n = |name: &str| frame_number(sheet, name);
    let (Some(pin), Some(loc), Some([begin, end])) = (n("PinX").zip(n("PinY")), n("LocPinX").zip(n("LocPinY")), ends(sheet, &Affine::IDENTITY))
    else {
        return false;
    };
    // The frame's map to its parent, a turn or a flip the sheet does not hold being none: the pin's place in the frame taken off, the flips, the turn, the pin.
    let flip = |name: &str| if n(name) == Some(1.0) { -1.0 } else { 1.0 };
    let (sin, cos) = n("Angle").unwrap_or(0.0).sin_cos();
    let at = |row: &diacraft_doc::Row| {
        let number = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number);
        let (u, v) = ((number("X")? - loc.0) * flip("FlipX"), (number("Y")? - loc.1) * flip("FlipY"));
        Some((pin.0 + cos * u - sin * v, pin.1 + sin * u + cos * v))
    };
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() <= AT_AN_END && (a.1 - b.1).abs() <= AT_AN_END;
    path.rows.len() == 2
        && first.row_type.as_deref() == Some("MoveTo")
        && second.row_type.as_deref() == Some("LineTo")
        && at(first).zip(at(second)).is_some_and(|(p, q)| near(p, begin) && near(q, end))
}

/// Puts into `delta` the sections of `b` that are not those of `a`, and the keys `a` has and `b` has not. A key with several sections is held against the same key's of `a` in their order.
pub(crate) fn section_delta_into(a: &[Arc<Section>], b: &[Arc<Section>], followed: Followed, delta: &mut Tier2Delta, steps: &mut u64) {
    // Of two sections of one key, the first is compared with the first and the second with the second.
    let mut held: BTreeMap<Key<'_>, VecDeque<&Arc<Section>>> = BTreeMap::new();
    for s in a {
        *steps = steps.saturating_add(1);
        held.entry((s.name.as_str(), s.ix)).or_default().push_back(s);
    }
    let mut kept: BTreeMap<Key<'_>, &Arc<Section>> = BTreeMap::new();
    let mut carried: BTreeSet<Key<'_>> = BTreeSet::new();
    for s in b {
        *steps = steps.saturating_add(1);
        let key = (s.name.as_str(), s.ix);
        kept.entry(key).or_insert(s);
        match held.get_mut(&key).and_then(VecDeque::pop_front) {
            Some(o) if Arc::ptr_eq(o, s) || section_same_to_save(followed, o, s, steps) => {}
            _ => {
                carried.insert(key);
                delta.sections.push(Arc::clone(s));
            }
        }
    }
    for (key, left) in held {
        *steps = steps.saturating_add(1);
        let Some(first) = left.front() else { continue };
        match kept.get(&key) {
            None => delta.removed_sections.push(SectionKey { name: first.name.clone(), ix: first.ix }),
            // The key has fewer sections than it had: what is left of it is carried in the place of them all.
            Some(now) if carried.insert(key) => delta.sections.push(Arc::clone(now)),
            Some(_) => {}
        }
    }
}
