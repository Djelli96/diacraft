/// What a shape is in a cross-functional flowchart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Frame,
    Lanes,
    Phases,
    Lane,
    Phase,
    Other,
}

impl Role {
        match word {
            FRAME | POOL => Role::Frame,
            LANES => Role::Lanes,
            PHASES => Role::Phases,
            LANE => Role::Lane,
            PHASE => Role::Phase,
            _ => Role::Other,
        }
    }
}
