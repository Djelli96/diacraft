
/// The most two-dimensional top-level shapes and group members the scene reads as obstacle candidates, in page order (the snap index's `MAX_INDEXED`). A shape past it is no
/// obstacle, and the first edit that meets the cut says so once.
/// The identity of a shared allocation as the scene read it: a weak pointer, which keeps the allocation's address from being given to another and holds none of its contents.
/// A value behind an `Arc` that is written is another allocation (`Arc::make_mut` copies a shared one and moves one that has a weak pointer), so equal pointers are the same value.
#[derive(Clone, Debug)]
struct Mark<T>(Option<Weak<T>>);

impl<T> Mark<T> {
    fn of(arc: Option<&Arc<T>>) -> Mark<T> {
        Mark(arc.map(Arc::downgrade))
    }

    fn same(&self, now: Option<&Arc<T>>) -> bool {
        match (&self.0, now) {
            (None, None) => true,
            (Some(kept), Some(now)) => std::ptr::eq(kept.as_ptr(), Arc::as_ptr(now)),
            _ => false,
        }
    }
}

/// The obstacle the router is given for a candidate.
fn obstacle_of(facts: &ObstacleFacts) -> Obstacle {
    Obstacle { id: facts.id, rect: rect_of(facts), pass_level: facts.pass_x, pass_upright: facts.pass_y }
}

/// The box of a candidate, as the router has boxes.
fn rect_of(facts: &ObstacleFacts) -> Rect {
    Rect { x0: facts.bounds.x0, y0: facts.bounds.y0, x1: facts.bounds.x1, y1: facts.bounds.y1 }
}

/// The wire the router is given for a connector's legs.
fn wire_of(id: u32, legs: &[(Point, Point)], glue: [Option<u32>; 2]) -> Wire {
    Wire { id, legs: legs.to_vec(), glued: glue }
}
