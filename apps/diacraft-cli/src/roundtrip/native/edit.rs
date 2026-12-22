/// The edit a run makes before the trip.
#[derive(Clone, Copy, Debug, PartialEq)]
    /// A salted edit of the plan's table.
    Kind(EditKind),
    /// `--move DX,DY`: the move edit with a delta of the caller's own.
    Shift(f64, f64),
}

impl Edit {
        match (args.edit, args.shift) {
            (Some(kind), _) => Some(Edit::Kind(kind)),
            (None, Some((dx, dy))) => Some(Edit::Shift(dx, dy)),
            (None, None) => None,
        }
    }

        match self {
            Edit::Kind(kind) => kind.word(),
            Edit::Shift(..) => EditKind::Move.word(),
        }
    }
}

