/// Which way the items of a classifier lie: `User.msvSDListDirection`, 0 left to right, 1 right to left, 2 top to bottom, 3 bottom to top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
        match n {
            Some(0.0) => Way::Right,
            Some(1.0) => Way::Left,
            Some(3.0) => Way::Up,
            _ => Way::Down,
        }
    }

        matches!(self, Way::Down | Way::Up)
    }

    /// Where a point lies along the way, increasing in the order of the items (the page's y axis is up).
