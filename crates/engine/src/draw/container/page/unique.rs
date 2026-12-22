
/// A list of shapes that holds each once and keeps the order they came in: a set beside a vector, so that a shape is asked about in one step and never by a search of the list
/// (the security scan's second finding: `out.contains` in a loop is the square of the length).
#[derive(Debug, Default)]
        Unique::default()
    }

    /// Adds the shape unless it is there. → whether it was added.
        let added = self.seen.insert(id);
        if added {
            self.order.push(id);
        }
        added
    }

