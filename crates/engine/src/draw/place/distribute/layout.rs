/// Where a distribution puts the shapes: in order along the axis, the line of each (see [`Span::key`]) and, for even gaps, the sizes of the boxes before it.
#[derive(Clone, Debug, PartialEq)]
impl Layout {
    /// The distance each shape that is not in place moves, along the axis, in the order of the shapes: the first and the last never do.
        self.order
            .iter()
            .zip(&self.keys)
            .filter_map(|(s, key)| {
                let by = key - s.key(way);
                (by.abs() > SAME_PLACE).then_some((s.id, by))
            })
            .collect()
    }
