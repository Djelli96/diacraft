/// A paragraph, or the part of one the range covers.
#[derive(Clone, Debug, PartialEq)]
}

impl Para {
    /// The side the lines stand on. `HorzAlign` 0 is the start of a line, which is the right of a right-to-left one, and 2 its end.
        match (self.align, self.rtl) {
            (Align::Left, true) => Align::Right,
            (Align::Right, true) => Align::Left,
            (align, _) => align,
        }
    }
}

