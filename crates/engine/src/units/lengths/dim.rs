/// What a field counts: a length, or an angle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dim {
    Length,
    Angle,
}

impl Dim {
        match self {
            Dim::Length => "a length",
            Dim::Angle => "an angle",
        }
    }
}

