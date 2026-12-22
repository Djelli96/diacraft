/// Which part of the family's words block a position's own text takes ((4)): the whole block when it holds both words or none, the lower half when it holds the
/// title and the name is a member's (Belt's), the upper half when it holds the name and the title is a member's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    Whole,
    Upper,
    Lower,
}

impl Half {
    /// The bottom and the top of the part, in the block from `bottom` to `top`.
        match self {
            Half::Whole => (bottom, top),
            Half::Upper => (mix(bottom, top, 0.5), top),
            Half::Lower => (bottom, mix(bottom, top, 0.5)),
        }
    }

    /// The part the position `at`'s own text takes, by its homes.
        match (homes.name.at == *at, homes.title.at == *at) {
            (true, false) => Half::Upper,
            (false, true) => Half::Lower,
            _ => Half::Whole,
        }
    }
}

