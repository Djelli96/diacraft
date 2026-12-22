}

impl Conn<'_> {
    /// The next point of the route for the end `w`: the first waypoint for the source and the last for the target.
        match w {
            Which::Source => self.mids.first().copied(),
            Which::Target => self.mids.last().copied(),
        }
    }
}

