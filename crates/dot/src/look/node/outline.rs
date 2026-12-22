#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outline {
    Box,
    Ellipse,
    Diamond,
}

impl Outline {
    /// How many times the width and the height of a box the outline has when it goes round the box and through its corners.
        match self {
            Outline::Box => 1.0,
            Outline::Ellipse => SQRT_2,
            Outline::Diamond => 2.0,
        }
    }
}
