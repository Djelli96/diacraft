//! The rings of one `path` of several subpaths (M-STENCIL and S-R60): each is a section of its own.
//!
//! draw.io fills a path by its winding number. DiaCraft fills the sections of a shape together by odd crossings, and in one section the way from a ring to the next is a
//! straight line of the fill. So a ring keeps its fill where the winding number is zero on one side of it and not on the other, and else only its line. Where a ring crosses
//! itself or another one, all keep their fill and the shape is counted, since odd crossings leave a part unfilled that two of them share.

use super::figure::Figure;
use super::machine::MAX_FIGURES;
use super::overlap::{Budget, Compared, Polygons, crosses_itself, of_ring, parts, polygons, shares_area};
use super::{Command, P, Painted};

/// Says in [`Painted::rings`] of each path of several subpaths which of them keep their fill.
pub(super) fn find(figures: &mut [Painted], w: f64, h: f64) -> Compared {
    let tolerance = w.max(h) / 1000.0;
    let mut budget = Budget::new();
    let mut overlap = false;
    let mut total = figures.len();
    for painted in figures.iter_mut() {
        let Figure::Path(commands) = &painted.figure else { continue };
        let moves = commands.iter().filter(|command| matches!(command, Command::Move(_))).count();
        let Some(more) = moves.checked_sub(1).filter(|more| *more > 0) else { continue };
        // Past the figures a stencil may hold, the path stays one section.
        let Some(sum) = total.checked_add(more).filter(|sum| *sum <= MAX_FIGURES) else {
            overlap |= painted.fill;
            continue;
        };
        total = sum;
        painted.rings = Some(if !painted.fill {
            vec![false; moves]
        } else if let Some(found) = polygons(&painted.figure, tolerance, &mut budget.points) {
            let (turns, crossed) = turning(&found.subpaths, tolerance, &mut budget);
            overlap |= crossed;
            turns
        } else {
            budget.points = 0;
            overlap = true;
            vec![true; moves]
        });
    }
    Compared { overlap, pairs: budget.spent() }
}

/// For each ring whether the fill changes across it, and whether one crosses itself or another one. Then, and past the budget, where the rings are taken as crossing, every
/// ring keeps its fill.
fn turning(rings: &[Vec<P>], tolerance: f64, budget: &mut Budget) -> (Vec<bool>, bool) {
    let all = || (vec![true; rings.len()], true);
    if rings.iter().any(|ring| crosses_itself(ring, tolerance, budget) != Some(false)) {
        return all();
    }
    let ways: Vec<i64> = rings.iter().map(|ring| way(ring, tolerance)).collect();
    let held: Vec<Polygons> = rings.iter().map(|ring| of_ring(ring.clone())).collect();
    // The winding number round each ring: that of the rings it lies in.
    let mut round = vec![0i64; rings.len()];
    for (i, (a, way_a)) in held.iter().zip(&ways).enumerate() {
        // The box of this ring is compared with that of each one before it.
        let Some(left) = budget.boxes.checked_sub(i) else { return all() };
        budget.boxes = left;
        for (j, (b, way_b)) in held.iter().zip(&ways).enumerate().take(i) {
            if !shares_area(a.around, b.around) {
                continue;
            }
            let (Some(of_a), Some(of_b)) = (parts(a, b, tolerance, budget), parts(b, a, tolerance, budget)) else { return all() };
            // Of two rings that are one and the same, the later one lies in the earlier one.
            let a_in_b = !of_a.outside && (of_a.inside || (!of_b.inside && !of_b.outside));
            let b_in_a = !of_b.outside && of_b.inside;
            if a_in_b && let Some(sum) = round.get_mut(i) {
                *sum += way_b;
            }
            if b_in_a && let Some(sum) = round.get_mut(j) {
                *sum += way_a;
            }
            if (of_a.inside && of_a.outside) || (of_b.inside && of_b.outside) {
                return all();
            }
        }
    }
    // A ring round no area keeps its fill: it says nothing of the others.
    let turns = round.iter().zip(&ways).map(|(&outside, &own)| own == 0 || (outside + own != 0) != (outside != 0)).collect();
    (turns, false)
}

/// 1 for a ring that runs clockwise on the page (y down), -1 for one that runs the other way round, 0 for one round no area.
fn way(ring: &[P], tolerance: f64) -> i64 {
    let Some(&first) = ring.first() else { return 0 };
    let twice: f64 = ring
        .windows(2)
        .filter_map(|pair| <[P; 2]>::try_from(pair).ok())
        .map(|[a, b]| (a.0 - first.0) * (b.1 - first.1) - (b.0 - first.0) * (a.1 - first.1))
        .sum();
    let least = tolerance * tolerance;
    if twice > least {
        1
    } else if twice < -least {
        -1
    } else {
        0
    }
}

/// Makes a figure of each subpath of the paths that [`find`] marked: a ring that does not keep the path's fill is drawn with its line alone, and one with neither is left out.
pub(super) fn apart(figures: &mut Vec<Painted>) {
    if figures.iter().all(|painted| painted.rings.is_none()) {
        return;
    }
    let mut out = Vec::with_capacity(figures.len());
    for painted in std::mem::take(figures) {
        match painted {
            Painted { fill, line, figure: Figure::Path(commands), rings: Some(turns) } => {
                for (ring, turn) in subpaths_of(commands).into_iter().zip(turns) {
                    let fill = fill && turn;
                    if ring.len() > 1 && (fill || line) {
                        out.push(Painted { fill, line, figure: Figure::Path(ring), rings: None });
                    }
                }
            }
            other => out.push(other),
        }
    }
    *figures = out;
}

/// The commands of each subpath, from its `move`; those before the first `move` draw nothing and are left out.
fn subpaths_of(commands: Vec<Command>) -> Vec<Vec<Command>> {
    let mut all: Vec<Vec<Command>> = Vec::new();
    for command in commands {
        if matches!(command, Command::Move(_)) {
            all.push(Vec::new());
        }
        if let Some(last) = all.last_mut() {
            last.push(command);
        }
    }
    all
}
