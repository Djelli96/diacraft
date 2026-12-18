//! The order in which Auto Align places the shapes of a diagram: from its first shapes along the connectors.
//!
//! Each shape is reached once, from one parent. A connector whose two shapes are nearly in line is followed before one between shapes that are not, the nearest to the start first, and of those
//! as near the first drawn. Every connector is followed at most once, so the walk costs the connectors and a heap of them.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::pair::{Lie, Link};

/// A shape as the walk reaches it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Step {
    pub shape: usize,
    /// The place in the list of links of the one that reached it; `None` for a shape the walk starts from.
    pub by: Option<usize>,
}

/// Walks `shapes` shapes along `links`: every shape once, each after the one it is reached from.
pub(super) fn walk(shapes: usize, links: &[Link]) -> Vec<Step> {
    let (down, up) = neighbours(shapes, links);
    let mut reached = vec![false; shapes];
    let mut steps = Vec::with_capacity(shapes);
    // What is left to follow, least first: whether the two shapes are on a slant, how many links it is from the start, and the order drawn.
    let mut todo: BinaryHeap<Reverse<(bool, usize, usize)>> = BinaryHeap::new();
    let mut take = |step: Step, depth: usize, todo: &mut BinaryHeap<Reverse<(bool, usize, usize)>>| {
        let Some(mark) = reached.get_mut(step.shape).filter(|mark| !**mark) else { return };
        *mark = true;
        steps.push(step);
        for &k in down.get(step.shape).into_iter().flatten() {
            let slanted = links.get(k).is_none_or(|link| link.lie == Lie::Slanted);
            todo.push(Reverse((slanted, depth.saturating_add(1), k)));
        }
    };
    for shape in starts(shapes, links, &down, &up) {
        take(Step { shape, by: None }, 0, &mut todo);
    }
    while let Some(Reverse((_, depth, k))) = todo.pop() {
        if let Some(link) = links.get(k) {
            take(Step { shape: link.to, by: Some(k) }, depth, &mut todo);
        }
    }
    steps
}

/// The links that leave each shape, and those that lead to it, by their places in `links`.
fn neighbours(shapes: usize, links: &[Link]) -> (Vec<Vec<usize>>, Vec<Vec<usize>>) {
    let (mut down, mut up) = (vec![Vec::new(); shapes], vec![Vec::new(); shapes]);
    for (k, link) in links.iter().enumerate() {
        if let (Some(from), Some(to)) = (down.get_mut(link.from), up.get_mut(link.to)) {
            from.push(k);
            to.push(k);
        }
    }
    (down, up)
}

/// The shapes the walk starts from: every shape no connector ends on, and for a loop that nothing outside it leads into, the shape its last-drawn connector begins on. Every shape is below one.
fn starts(shapes: usize, links: &[Link], down: &[Vec<usize>], up: &[Vec<usize>]) -> Vec<usize> {
    // The heads: the shapes, in the order drawn, that no walk from an earlier head reached, so every shape is below one. Taken from the last one back, a head that no later head leads to is
    // led to only from inside its own loop: an earlier head that led to it would have reached it.
    let mut seen = vec![false; shapes];
    let mut heads = Vec::new();
    for n in 0..shapes {
        if !reach(n, down, &mut seen, |k| links.get(k).map(|link| link.to)).is_empty() {
            heads.push(n);
        }
    }
    let mut below = vec![false; shapes];
    let mut above = vec![false; shapes];
    // The ring each shape is in (the shapes that lead to a head), and where each ring starts: its head until a connector inside it says otherwise.
    let mut ring_of: Vec<Option<usize>> = vec![None; shapes];
    let mut starts = Vec::new();
    for &head in heads.iter().rev() {
        if reach(head, down, &mut below, |k| links.get(k).map(|link| link.to)).is_empty() {
            continue;
        }
        for n in reach(head, up, &mut above, |k| links.get(k).map(|link| link.from)) {
            if let Some(slot) = ring_of.get_mut(n) {
                *slot = Some(starts.len());
            }
        }
        starts.push(head);
    }
    // A loop starts where the connector drawn last inside it begins.
    for link in links {
        if let (Some(Some(a)), Some(Some(b))) = (ring_of.get(link.from), ring_of.get(link.to))
            && a == b
            && let Some(start) = starts.get_mut(*a)
        {
            *start = link.from;
        }
    }
    starts
}

/// The shapes reached from `from` along the links `lists` gives each shape, `far` naming the other end of a link: `from` first, and none that `seen` marks already. Each is marked.
fn reach(from: usize, lists: &[Vec<usize>], seen: &mut [bool], far: impl Fn(usize) -> Option<usize>) -> Vec<usize> {
    let mut found = Vec::new();
    let mut todo = vec![from];
    while let Some(n) = todo.pop() {
        let Some(mark) = seen.get_mut(n).filter(|mark| !**mark) else { continue };
        *mark = true;
        found.push(n);
        todo.extend(lists.get(n).into_iter().flatten().filter_map(|&k| far(k)));
    }
    found
}
