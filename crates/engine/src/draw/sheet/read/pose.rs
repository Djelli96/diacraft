
/// The cells that set a shape's frame, with the page's `x` right and `y` up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub pin: P,
    pub loc: P,
    pub angle: f64,
    pub flip_x: bool,
    pub flip_y: bool,
}

impl Pose {
    /// A point of the shape's frame in its parent's: subtract the local pin, flip, turn counterclockwise, add the pin.
    pub fn up(&self, p: P) -> P {
        let (x, y) = self.turn((p.0 - self.loc.0, p.1 - self.loc.1));
        (x + self.pin.0, y + self.pin.1)
    }

    /// A direction (a vector) of the shape's frame in its parent's: flips and the turn, and no move.
        self.turn(v)
    }

    fn turn(&self, v: P) -> P {
        let (x, y) = (if self.flip_x { -v.0 } else { v.0 }, if self.flip_y { -v.1 } else { v.1 });
        let (s, c) = self.angle.sin_cos();
        (x * c - y * s, x * s + y * c)
    }

    /// A direction of the parent's frame in the shape's: the steps of [`Pose::up_vector`] in reverse.
        let (s, c) = (-self.angle).sin_cos();
        let (x, y) = (v.0 * c - v.1 * s, v.0 * s + v.1 * c);
        (if self.flip_x { -x } else { x }, if self.flip_y { -y } else { y })
    }

    /// A point of the parent's frame in the shape's: the steps of [`Pose::up`] in reverse.
        let (s, c) = (-self.angle).sin_cos();
        let (dx, dy) = (p.0 - self.pin.0, p.1 - self.pin.1);
        let (x, y) = (dx * c - dy * s, dx * s + dy * c);
        (if self.flip_x { -x } else { x } + self.loc.0, if self.flip_y { -y } else { y } + self.loc.1)
    }

    /// Whether the shape is turned or flipped.
    pub fn is_turned_or_flipped(&self) -> bool {
        self.angle.abs() > 1.0e-9 || self.flip_x || self.flip_y
    }
}
