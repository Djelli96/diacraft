//! The children of one parent that stand in a column or a row, lined up on the middle line of one of them.
//!
//! The children a shape leads, on one side of it, whose boxes overlap one another across the links make a stack: a column beside the parent or a row over or under it. The child of the stack
//! on a straight link leads, even when it is too far from its parent to be lined up itself; with none on a straight link, the child nearest the parent's middle line does. Each child
//! knows the one next to it on the way to the leader, which Auto Align & Space counts its space from.
//! **What it costs**: the children of each parent are sorted twice.

use diacraft_sort::SharedSort as _;

use super::super::scope::Piece;
use super::super::turn::{TOUCH, overlap};
use super::pair::{Lie, Link};
use super::walk::Step;

/// The line a child takes from the leader of its stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Along {
    /// The child of the stack whose middle line the others take.
    pub leader: usize,
    /// Whether the stack is a column beside its parent (the others take the leader's x) or a row over or under it (they take its y).
    pub column: bool,
    /// The child of the stack next to this one on the way to the leader, the leader itself for the one beside it: the spacing is counted from it.
    pub toward: usize,
}

/// A child of a stack as it is sorted: the box across the stack, the place of its link in the list, how far its middle is from the parent's middle line (signed) and whether its link is
/// straight.
struct Member {
    lo: f64,
    hi: f64,
    link: usize,
    child: usize,
    off: f64,
    straight: bool,
}

/// For each of `pieces`, the line it takes from the leader of its stack, `None` for a shape that is no member of one and for a leader. `steps` is the walk, which says whose child a shape is.
pub(super) fn stacks(pieces: &[&Piece], links: &[Link], steps: &[Step]) -> Vec<Option<Along>> {
    let mut lined = vec![None; pieces.len()];
    // The children each shape leads in the walk, by the place of their links.
    let mut kids: Vec<Vec<(usize, usize)>> = vec![Vec::new(); pieces.len()];
    for step in steps {
        if let Some((k, link)) = step.by.and_then(|k| links.get(k).map(|link| (k, link)))
            && let Some(list) = kids.get_mut(link.from)
        {
            list.push((k, step.shape));
        }
    }
    for (parent, list) in kids.iter().enumerate() {
        let Some(&parent) = pieces.get(parent) else { continue };
        if list.len() < 2 {
            continue;
        }
        // The four sides: right, left, above, below.
        let mut sides: [Vec<Member>; 4] = std::array::from_fn(|_| Vec::new());
        for &(k, child) in list {
            let (Some(link), Some(&piece)) = (links.get(k), pieces.get(child)) else { continue };
            let Some((column, positive)) = side_of(link.lie, parent, piece) else { continue };
            let (lo, hi) = if column { (piece.extent().0, piece.extent().2) } else { (piece.extent().1, piece.extent().3) };
            // A column stands beside the parent, so the middle line it is counted from is the parent's horizontal one.
            let off = if column { piece.centre.1 - parent.centre.1 } else { piece.centre.0 - parent.centre.0 };
            let at = usize::from(!column) * 2 + usize::from(positive);
            if let Some(side) = sides.get_mut(at) {
                side.push(Member { lo, hi, link: k, child, off, straight: link.lie != Lie::Slanted });
            }
        }
        for (at, side) in sides.iter_mut().enumerate() {
            line_up(side, at < 2, &mut lined);
        }
    }
    lined
}

/// The side of its parent a child stands on, as whether it is a column (right or left) and whether it is on the positive side; `None` for a box that lies over its parent's. A slanted
/// child that is apart both ways takes the side its middle is furthest along.
fn side_of(lie: Lie, parent: &Piece, child: &Piece) -> Option<(bool, bool)> {
    let d = (child.centre.0 - parent.centre.0, child.centre.1 - parent.centre.1);
    let column = match lie {
        Lie::Level => true,
        Lie::Upright => false,
        Lie::Slanted if overlap(parent.extent(), child.extent()) => return None,
        Lie::Slanted => d.0.abs() >= d.1.abs(),
    };
    Some((column, if column { d.0 >= 0.0 } else { d.1 >= 0.0 }))
}

/// The stacks of one side: the children sorted along their boxes, each run of overlapping ones a stack, and in each of two or more children the leader's line given to the others.
fn line_up(side: &mut [Member], column: bool, lined: &mut [Option<Along>]) {
    side.shared_sort_by(|a, b| a.lo.total_cmp(&b.lo).then(a.link.cmp(&b.link)));
    let mut from = 0;
    let mut hi = f64::NEG_INFINITY;
    for at in 0..=side.len() {
        let next = side.get(at);
        // A box that starts where the stack so far ends, or a missing one, ends the stack.
        if next.is_some_and(|m| m.lo < hi - TOUCH) {
            hi = next.map_or(hi, |m| hi.max(m.hi));
            continue;
        }
        if let Some(stack) = side.get(from..at) {
            take_the_lead(stack, column, lined);
        }
        from = at;
        hi = next.map_or(f64::NEG_INFINITY, |m| m.hi);
    }
}

/// The leader of `stack`, the child on a straight link nearest the parent's middle line or, with none, the nearest child, the first drawn of equals; the others take its line, and each is
/// spaced from the child between it and the leader.
fn take_the_lead(stack: &[Member], column: bool, lined: &mut [Option<Along>]) {
    if stack.len() < 2 {
        return;
    }
    let nearest = |a: &&Member, b: &&Member| a.off.abs().total_cmp(&b.off.abs()).then(a.link.cmp(&b.link));
    let Some(leader) = stack.iter().filter(|m| m.straight).min_by(nearest).or_else(|| stack.iter().min_by(nearest)).map(|m| m.child) else { return };
    // From one end of the stack to the other, along the links: the children before the leader are spaced from the one after them, those after it from the one before them.
    let mut order: Vec<&Member> = stack.iter().collect();
    order.shared_sort_by(|a, b| a.off.total_cmp(&b.off).then(a.link.cmp(&b.link)));
    let Some(lead) = order.iter().position(|m| m.child == leader) else { return };
    for (i, member) in order.iter().enumerate() {
        let toward = match i.cmp(&lead) {
            std::cmp::Ordering::Less => order.get(i + 1),
            std::cmp::Ordering::Equal => continue,
            std::cmp::Ordering::Greater => i.checked_sub(1).and_then(|before| order.get(before)),
        };
        if let (Some(toward), Some(slot)) = (toward, lined.get_mut(member.child)) {
            *slot = Some(Along { leader, column, toward: toward.child });
        }
    }
}
