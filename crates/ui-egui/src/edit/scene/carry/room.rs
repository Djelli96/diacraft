
/// The most bytes of one `PolylineTo` constructor that a shape's room lets be read: more is refused whatever the page has left.
const SHAPE_CONSTRUCTOR_BYTES: usize = (MAX_SHAPE_VERTICES + 1) * VERTEX_BYTES;

/// What the shapes of one page share, and how much is left of it: the members read so far, and what is left of the vertices and bytes of constructors and of the looks into the
/// text blocks of members that are not read as items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    members: usize,
    vertices: usize,
    bytes: usize,
    visits: usize,
}
impl Room {
    /// The room that is left in `reading` when `members` members have been read.
        Room { members, vertices: reading.polylines.vertices.get(), bytes: reading.polylines.bytes.get(), visits: reading.visits.get() }
    }

        Spent {
            members: end.members.saturating_sub(self.members),
            vertices: self.vertices.saturating_sub(end.vertices),
            bytes: self.bytes.saturating_sub(end.bytes),
            visits: self.visits.saturating_sub(end.visits),
        }
    }

        self.members.saturating_add(spent.members) < MAX_MEMBERS
            && self.vertices >= spent.vertices.saturating_add(MAX_SHAPE_VERTICES)
            && self.bytes >= spent.bytes.saturating_add(SHAPE_CONSTRUCTOR_BYTES)
            && self.visits > spent.visits
    }

        self.members < MAX_MEMBERS && self.vertices >= MAX_SHAPE_VERTICES && self.bytes >= SHAPE_CONSTRUCTOR_BYTES && self.visits >= 1
    }
}

