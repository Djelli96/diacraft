
/// What an outline is built from: the style, the box of the shape and which way it is turned, and the place of a swimlane's body fill.
}

impl Ctx<'_> {
    /// Whether `direction` turns the outline a quarter: the shape is then built in a box of swapped sides.
        matches!(self.direction, Direction::South | Direction::North)
    }

    /// The box the shape is built in: the box, with its sides swapped for a quarter turn.
