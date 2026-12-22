/// The four sides, as the arrows of a shape and the directions of `connector.autoconnect` are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Right,
    Left,
    Up,
    Down,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::Right, Side::Left, Side::Up, Side::Down];

        match self {
            Side::Right => Dir::Right,
            Side::Left => Dir::Left,
            Side::Up => Dir::Up,
            Side::Down => Dir::Down,
        }
    }

    /// The side an arrow key of the drawing stands for.
        match key {
            Key::ArrowRight => Some(Side::Right),
            Key::ArrowLeft => Some(Side::Left),
            Key::ArrowUp => Some(Side::Up),
            Key::ArrowDown => Some(Side::Down),
            _ => None,
        }
    }
}

