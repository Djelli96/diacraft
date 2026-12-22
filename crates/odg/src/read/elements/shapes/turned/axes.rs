
/// The linear map of a turn and flips: the flips first, then the turn counterclockwise.
        let (sin, cos) = turn.angle.sin_cos();
        Axes { turn, sin, cos }
    }

    /// A point of the group's axes on the page: `R(a) F p`.
        let (u, v) = (u * self.turn.flips.0, v * self.turn.flips.1);
        (u * self.cos - v * self.sin, u * self.sin + v * self.cos)
    }

    /// A point of the page in the group's axes: `F R(-a) p`.
        let (u, v) = (x * self.cos + y * self.sin, -x * self.sin + y * self.cos);
        (u * self.turn.flips.0, v * self.turn.flips.1)
    }

