/// How a classifier holds a point: in its box, or in the band below it.
#[derive(Clone, Copy, Debug)]
}

impl Hold {
    /// Whether this hold takes a shape from `other`: a box beats a band; of two boxes the smaller wins, and of two bands the one whose bottom edge is nearer (our reading).
        if self.band != other.band {
            return !self.band;
        }
        self.measure < other.measure
    }
}

