//! An end that LibreOffice glued to another connector (the owner's ruling Q-CG2, 2026-12-05, as the spec is written).
//!
//! A `draw:connector` whose `draw:start-shape` or `draw:end-shape` names another `draw:connector` is glued to it by LibreOffice, which puts the end at the connector's own end or at the middle
//! of it whatever the file says. The reference application never glues to the whole of a connector: it glues to a connection point it adds. So the reader does the same: the end is
//! **point glue to a row at the place the file draws the end** (the form: plain values in the target's frame, `DirX`, `DirY`, `Type` and `AutoGen` 0), and it replaces the whole-shape glue
//! for a one-dimensional target.
//!
//! * **The place is the file's.** The end keeps the place its `svg:x1` or `svg:x2` and `svg:y1` or `svg:y2` give, on the connector or off it.
//! * **A point the connector has is taken.** A connector read from a file has the four standard points of its frame (top, left, bottom, right, rows 0 to 3), which for a connector's
//!   line are its begin (row 1), its middle (rows 0 and 2) and its end (row 3); an end the file draws within a millionth of an inch of one takes the first, and an end at the place of a row
//!   an earlier end added (to the millionth of an inch) takes that row. Any other place adds a row, numbered from 4 in the order of the file, **and no connector is given more than
//!   [`MOST_ROWS`]**: an end past that is read as it was before this rule, glued to the whole of the connector.
//! * **Both of a pair are found in pass 1**, so that the connector that is read first holds the row's number and the target, read before or after, holds the row.
//! * **A loop is free.** Ends that name each other round a ring of connectors would make cells that read each other: they are left free at the file's place, with a warning.
//! * **What is left alone:** a connector with a `draw:transform`, or one that lists `draw:glue-point` elements of its own, is no target (its rows are not the four standard ones, or its frame
//!   is not the line's), and an end of a connector with a transform is not converted: those ends are glued to the whole of the shape as before.

use std::collections::{HashMap, HashSet};

/// A place in inches as the file gives it (y down).
pub(crate) type At = (f64, f64);

/// How near a place may be to a point and be at it: a millionth of an inch.
const SAME: f64 = 1.0e-6;

/// The most rows one connector is given for the ends that name it: the model's own limit of rows in a `Connection` section. An end that would add a row past it is left to the whole of the
/// connector, as a reader that knew nothing of CONN-GLUE reads it (a file that names one connector from more places than that is no drawing, and the work stays in step with the file's size).
const MOST_ROWS: usize = 4_096;

/// What pass 1 saw of a modelled `draw:connector`.
#[derive(Clone, Debug)]
pub(crate) struct Seen<'t> {
    /// The element's address, as the walk numbers it.
    pub key: usize,
    /// Where the connector begins and ends in the file (y down), in inches.
    pub ends: [At; 2],
    /// The shapes the begin and the end name, if they do.
    pub names: [Option<&'t str>; 2],
    /// Whether the connector's frame is the line between its ends and its points are the four standard ones: no `draw:transform`, no `draw:glue-point` of its own.
    pub plain: bool,
}

/// The glue an end has instead of the whole of the connector it names: the target's model `ID` and the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub target: u32,
    pub row: u32,
}

/// What pass 1's results make of the ends that name a connector.
#[derive(Debug, Default)]
pub(crate) struct Onto {
    /// The glue of each end that names a plain connector, by the address of the connector element and `true` for its begin.
    pub assigned: HashMap<(usize, bool), Row>,
    /// The places each target connector gets a row at, in the order of the file: the first is row 4.
    pub rows: HashMap<usize, Vec<At>>,
    /// The ends left free: they name a connector that, through its own ends, names the connector they belong to.
    pub free: HashSet<(usize, bool)>,
}

fn same(a: At, b: At) -> bool {
    (a.0 - b.0).abs() <= SAME && (a.1 - b.1).abs() <= SAME
}

/// The first standard row of a connector `from` the place `at` is at: 1 at the begin, 0 at the middle, 3 at the end.
fn standard_row(seen: &Seen<'_>, at: At) -> Option<u32> {
    let [begin, end] = seen.ends;
    let middle = ((begin.0 + end.0) / 2.0, (begin.1 + end.1) / 2.0);
    if same(at, middle) {
        Some(0)
    } else if same(at, begin) {
        Some(1)
    } else if same(at, end) {
        Some(3)
    } else {
        None
    }
}

/// The glue of every end of `seen` that names a plain connector. `by_name` finds an element by the name an end gives, and `id_of` the model `ID` of an element that the page models.
pub(crate) fn resolve<'t>(seen: &[Seen<'t>], by_name: &HashMap<&'t str, usize>, id_of: impl Fn(usize) -> Option<u32>) -> Onto {
    let mut out = Onto::default();
    if seen.is_empty() {
        return out;
    }
    // Where each added row is, by the connector and the place to a millionth of an inch: one look finds an end's row, whatever the number of ends (a list searched for each end was quadratic).
    let mut placed: HashMap<(usize, i64, i64), usize> = HashMap::new();
    let plain: HashMap<usize, &Seen<'t>> = seen.iter().map(|s| (s.key, s)).collect();
    // Which connector each connector's ends hang on: the edges of the graph a loop is looked for in.
    let mut edges: HashMap<usize, Vec<usize>> = HashMap::new();
    for g in seen.iter().filter(|s| s.plain) {
        for (at, begin) in [(g.ends[0], true), (g.ends[1], false)] {
            let Some(name) = g.names[usize::from(!begin)] else { continue };
            let Some(&key) = by_name.get(name) else { continue };
            let Some(target) = plain.get(&key).filter(|t| t.plain && t.key != g.key) else { continue };
            let Some(target_id) = id_of(target.key) else { continue };
            let row = match standard_row(target, at) {
                Some(row) => row,
                None => {
                    if !(at.0.is_finite() && at.1.is_finite()) {
                        continue;
                    }
                    let cell = (target.key, (at.0 / SAME).round() as i64, (at.1 / SAME).round() as i64);
                    let at_row = match placed.get(&cell) {
                        Some(row) => *row,
                        None => {
                            let held = out.rows.entry(target.key).or_default();
                            if held.len() >= MOST_ROWS {
                                continue;
                            }
                            held.push(at);
                            placed.insert(cell, held.len().saturating_sub(1));
                            held.len().saturating_sub(1)
                        }
                    };
                    4u32.saturating_add(u32::try_from(at_row).unwrap_or(u32::MAX))
                }
            };
            out.assigned.insert((g.key, begin), Row { target: target_id, row });
            let list = edges.entry(g.key).or_default();
            if !list.contains(&target.key) {
                list.push(target.key);
            }
        }
    }
    // A connector that is on a ring of connectors: its ends that name a connector of the ring are free.
    let ring = on_a_ring(&edges);
    if !ring.is_empty() {
        for g in seen {
            for begin in [true, false] {
                let Some(name) = g.names[usize::from(!begin)] else { continue };
                let Some(&target) = by_name.get(name) else { continue };
                if ring.contains(&g.key) && ring.contains(&target) && out.assigned.remove(&(g.key, begin)).is_some() {
                    out.free.insert((g.key, begin));
                }
            }
        }
    }
    out
}

/// The connectors that lie on a ring of `edges` (a connector that reaches itself): found with one walk of each, a connector visited once.
fn on_a_ring(edges: &HashMap<usize, Vec<usize>>) -> HashSet<usize> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Walking,
        Done,
    }
    let mut marks: HashMap<usize, Mark> = HashMap::new();
    let mut ring: HashSet<usize> = HashSet::new();
    let mut keys: Vec<usize> = edges.keys().copied().collect();
    keys.sort_unstable();
    for start in keys {
        if marks.contains_key(&start) {
            continue;
        }
        // The walk keeps its own stack: no input makes it recurse. Each entry is a connector and the next of its edges to follow.
        let mut path: Vec<(usize, usize)> = vec![(start, 0)];
        marks.insert(start, Mark::Walking);
        while let Some((node, at)) = path.last().copied() {
            let next = edges.get(&node).and_then(|list| list.get(at)).copied();
            let Some(next) = next else {
                marks.insert(node, Mark::Done);
                path.pop();
                continue;
            };
            if let Some(top) = path.last_mut() {
                top.1 = top.1.saturating_add(1);
            }
            match marks.get(&next) {
                Some(Mark::Walking) => {
                    // A ring: every connector on the path from `next` to here.
                    let from = path.iter().position(|(n, _)| *n == next).unwrap_or(0);
                    ring.extend(path.iter().skip(from).map(|(n, _)| *n));
                }
                Some(Mark::Done) => {}
                None => {
                    marks.insert(next, Mark::Walking);
                    path.push((next, 0));
                }
            }
        }
    }
    ring
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn seen<'t>(key: usize, ends: [At; 2], names: [Option<&'t str>; 2]) -> Seen<'t> {
        Seen { key, ends, names, plain: true }
    }

    fn named<'t>(list: &[(&'t str, usize)]) -> HashMap<&'t str, usize> {
        list.iter().copied().collect()
    }

    #[test]
    fn an_end_at_the_middle_of_a_connector_takes_its_first_standard_row_and_one_off_it_adds_a_row() {
        // C1 from (0.5, 2) to (4, 2) inches; C2's end at its middle, C3's off it, and C4's at the place C3's row was added at.
        let c1 = seen(1, [(0.5, 2.0), (4.0, 2.0)], [None, None]);
        let c2 = seen(2, [(1.0, 5.0), (2.25, 2.0)], [None, Some("c1")]);
        let c3 = seen(3, [(1.0, 6.0), (3.0, 3.0)], [None, Some("c1")]);
        let c4 = seen(4, [(1.0, 7.0), (3.0, 3.0)], [None, Some("c1")]);
        let c5 = seen(5, [(0.5, 2.0), (1.0, 1.0)], [Some("c1"), None]);
        let found = resolve(&[c1, c2, c3, c4, c5], &named(&[("c1", 1)]), |key| u32::try_from(key).ok());
        assert_eq!(found.assigned.get(&(2, false)), Some(&Row { target: 1, row: 0 }), "the middle is the top point");
        assert_eq!(found.assigned.get(&(3, false)), Some(&Row { target: 1, row: 4 }), "the first row added");
        assert_eq!(found.assigned.get(&(4, false)), Some(&Row { target: 1, row: 4 }), "a second end at the same place takes it");
        assert_eq!(found.assigned.get(&(5, true)), Some(&Row { target: 1, row: 1 }), "the begin is the left point");
        assert_eq!(found.rows.get(&1), Some(&vec![(3.0, 3.0)]));
        assert!(found.free.is_empty());
    }

    #[test]
    fn the_rows_one_connector_is_given_are_found_by_place_and_stop_at_the_most() {
        let mut list = vec![seen(1, [(0.5, 2.0), (4.0, 2.0)], [None, None])];
        // MOST_ROWS + 10 ends at places of their own, then one at the place of the first added row.
        for i in 0..(MOST_ROWS + 10) {
            list.push(seen(i + 2, [(0.0, 0.0), (1.0 + i as f64 * 1.0e-3, 3.0)], [None, Some("c1")]));
        }
        list.push(seen(MOST_ROWS + 12, [(0.0, 0.0), (1.0, 3.0)], [None, Some("c1")]));
        let found = resolve(&list, &named(&[("c1", 1)]), |key| u32::try_from(key).ok());
        assert_eq!(found.rows.get(&1).map(Vec::len), Some(MOST_ROWS));
        assert_eq!(found.assigned.get(&(2, false)), Some(&Row { target: 1, row: 4 }));
        let last = found.assigned.get(&(MOST_ROWS + 12, false));
        assert_eq!(last, Some(&Row { target: 1, row: 4 }), "an end at the place of a row takes it, however many rows there are: {last:?}");
        assert!(!found.assigned.contains_key(&(MOST_ROWS + 11, false)), "an end past the most is left whole");
    }

    #[test]
    fn ends_that_hang_on_each_other_round_a_ring_are_free() {
        let a = seen(1, [(0.0, 0.0), (1.0, 0.0)], [None, Some("b")]);
        let b = seen(2, [(0.0, 1.0), (1.0, 1.0)], [None, Some("a")]);
        let c = seen(3, [(0.0, 2.0), (1.0, 2.0)], [None, Some("a")]);
        let found = resolve(&[a, b, c], &named(&[("a", 1), ("b", 2)]), |key| u32::try_from(key).ok());
        assert!(found.free.contains(&(1, false)) && found.free.contains(&(2, false)), "{found:?}");
        assert!(!found.assigned.contains_key(&(1, false)) && !found.assigned.contains_key(&(2, false)));
        assert!(found.assigned.contains_key(&(3, false)), "a connector that only hangs on the ring is glued: {found:?}");
    }

    #[test]
    fn a_connector_is_not_its_own_target_and_one_that_is_not_plain_is_no_target() {
        let mut turned = seen(2, [(0.0, 0.0), (2.0, 0.0)], [None, None]);
        turned.plain = false;
        let own = seen(1, [(0.0, 0.0), (1.0, 0.0)], [None, Some("a")]);
        let onto_turned = seen(3, [(0.0, 1.0), (1.0, 1.0)], [None, Some("t")]);
        let found = resolve(&[own, turned, onto_turned], &named(&[("a", 1), ("t", 2)]), |key| u32::try_from(key).ok());
        assert!(found.assigned.is_empty(), "{found:?}");
    }
}
