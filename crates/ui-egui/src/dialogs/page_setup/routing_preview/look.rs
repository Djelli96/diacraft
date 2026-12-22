/// The look of a jump (`LineJumpStyle`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    Arc,
    Gap,
    Square,
    /// A many-sided arc of this many sides, 2 to 7.
    Sides(u8),
}

impl Look {
    /// The look a `LineJumpStyle` code says: 0 and 1 an arc, 2 a gap, 3 a square, 4 to 9 two to seven sides; another is an arc.
        match code {
            2 => Look::Gap,
            3 => Look::Square,
            4..=9 => Look::Sides(u8::try_from(code - 2).unwrap_or(2)),
            _ => Look::Arc,
        }
    }

        match self {
            Look::Arc => "arc",
            Look::Gap => "gap",
            Look::Square => "square",
            Look::Sides(2) => "sides2",
            Look::Sides(3) => "sides3",
            Look::Sides(4) => "sides4",
            Look::Sides(5) => "sides5",
            Look::Sides(6) => "sides6",
            Look::Sides(_) => "sides7",
        }
    }
}

