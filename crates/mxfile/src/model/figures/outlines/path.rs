/// The rows of one section of a stencil (M-STENCIL), which the table's shares of the box cannot say.
#[derive(Clone, Debug, PartialEq)]
}

/// One path: a `Geometry` section.
#[derive(Clone, Debug, PartialEq)]
    /// Whether it takes the shape's fill (`NoFill` 0).
    pub(super) fill: bool,
    /// Whether it draws the shape's line (`NoLine` 0).
    pub(super) line: bool,
    /// The rows of a stencil's section, written in place of `segs`.
    pub(super) free: Option<Free>,
}

impl Path {
        Path { fill, line, segs, free: None }
    }

    /// A section of a stencil.
        Path { fill, line, segs: Vec::new(), free: Some(free) }
    }

    /// A closed polygon: a move to its first point, a line to each of the others and a line back to the first.
        let mut segs = Vec::with_capacity(points.len() + 1);
        for (i, p) in points.iter().chain(points.first()).enumerate() {
            segs.push(if i == 0 { Seg::Move(p.0, p.1) } else { Seg::Line(p.0, p.1) });
        }
        Path::new(true, true, segs)
    }

    /// Lines, each from a point to a point, with no fill.
        let mut segs = Vec::with_capacity(lines.len() * 2);
        for (from, to) in lines {
            segs.push(Seg::Move(from.0, from.1));
            segs.push(Seg::Line(to.0, to.1));
        }
        Path::new(false, true, segs)
    }
}

