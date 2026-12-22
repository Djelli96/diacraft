/// The ends as they are placed, one step at a time: the end itself, and the place the other end aims at (a floating end's is its shape's centre until it has been placed).
#[derive(Default)]
        if let Some(slot) = self.ends.get_mut(w.index()) {
            *slot = end;
        }
        if let Some(slot) = self.anchors.get_mut(w.index()) {
            *slot = anchor;
        }
    }

        self.anchors.get(w.index()).copied().flatten()
    }

    /// Where the end `w` aims: the next point of the route, else where the other end is (or its shape's centre), else a point to the east of its own shape.
        conn.way_ref(w).or(self.anchor(w.other())).unwrap_or(Pt { x: tgt.xf.centre.x + 1.0, y: tgt.xf.centre.y })
    }
}

