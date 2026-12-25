//! What a point of the page takes of the scene's shapes: a shape by its geometry, then by its words, and a group by its parts too.

use std::cell::OnceCell;
use std::collections::HashSet;

use super::{Item, Kind, MAX_GROUP_DEPTH, Scene};
use crate::edit::geom::{P, inside_polygon, near_polyline};

impl Scene {
    /// The front-most member of group `group` at `p` (one level down), with `tol` inches of reach round a line: by its geometry, and where no member's geometry is there, by its text block.
    pub fn hit_child(&self, group: u32, p: P, tol: f64) -> Option<&Item> {
        self.met_first(|| self.children_of(group).rev(), p, tol, |member| self.selectable(member.id))
    }

    /// The front-most shape at `p`, with `tol` inches of reach round a line. **By its geometry first, and only where no shape's geometry is at `p` by its text block**: the topmost shape
    /// whose geometry is there is met exactly as it always was, and a click that is on no geometry meets the topmost shape that has a text block there (the name that sits under a shape,
    /// outside its frame). A shape's own text block, which the geometry of an ordinary shape covers, is never in the way of the shapes behind it.
    pub fn hit(&self, p: P, tol: f64) -> Option<&Item> {
        self.hit_where(p, tol, |_| true)
    }

    /// The front-most shape at `p` that `takes` and the layers allow a click to pick, by [`Scene::hit`]'s order: geometry first, then text blocks.
    pub(crate) fn hit_where(&self, p: P, tol: f64, takes: impl Fn(&Item) -> bool) -> Option<&Item> {
        self.met_first(|| self.items.iter().rev(), p, tol, |item| self.selectable(item.id) && takes(item))
    }

    /// The first of the items `items` makes (front to back) that `takes` and whose geometry is at `p`, else the first that `takes` and has a text block at `p`. **A group's
    /// members are its geometry too**: a face of a Cube lies beyond the Cube's own path, and a face of a 3-D box beyond its frame as well.
    fn met_first<'a, I: Iterator<Item = &'a Item>>(&self, items: impl Fn() -> I, p: P, tol: f64, takes: impl Fn(&Item) -> bool) -> Option<&'a Item> {
        // Found by one walk of the page's members, and only where a group's own path is not at the point.
        let holding = OnceCell::new();
        let by_part = |item: &Item| item.kind == Kind::Group && holding.get_or_init(|| self.groups_holding(p, tol)).contains(&item.id);
        let geometry = items().find(|item| takes(item) && (item.hit(p, tol) || by_part(item)));
        geometry.or_else(|| items().find(|item| takes(item) && item.hit_text(p, tol)))
    }

    /// Every group that a member at `p` is in, at any depth, each member met by its own path and only where it paints something: a box that only holds words is no part that is seen, and
    /// its words are met as words. A member that a click may not pick gives nothing.
    fn groups_holding(&self, p: P, tol: f64) -> HashSet<u32> {
        let mut found = HashSet::new();
        let at_point = self
            .members
            .iter()
            .filter(|member| in_bounds(member, p, tol) && self.selectable(member.id) && member.hit(p, tol) && paints_at(member, p, tol));
        for member in at_point {
            let mut parent = member.parent;
            // A chain of parents is as long as the groups nest, which the scene read to at most MAX_GROUP_DEPTH levels.
            for _ in 0..=MAX_GROUP_DEPTH {
                let Some(id) = parent else { break };
                found.insert(id);
                parent = self.get(id).and_then(|above| above.parent);
            }
        }
        found
    }
}

/// Whether `p` is in the box of `item`, with `tol` inches of reach round it: a member elsewhere is not asked.
fn in_bounds(item: &Item, p: P, tol: f64) -> bool {
    let (lo, hi) = item.bounds;
    p.0 >= lo.0 - tol && p.0 <= hi.0 + tol && p.1 >= lo.1 - tol && p.1 <= hi.1 + tol
}

/// Whether `p` is on a path that `member` paints, or inside a closed one: a line or a fill that shows, or a picture.
fn paints_at(member: &Item, p: P, tol: f64) -> bool {
    let area = member.kind != Kind::Connector;
    member.painted_paths().any(|path| {
        if area && path.len() >= 3 { inside_polygon(path, p) || near_polyline(path, true, p, tol) } else { near_polyline(path, false, p, tol) }
    })
}
