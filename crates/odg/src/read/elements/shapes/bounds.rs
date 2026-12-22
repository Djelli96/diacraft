
/// A box on the page (inches, y up): what a shape takes up, for the box of the group that holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bounds {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
}

impl Bounds {
    /// The box of a frame of `w` by `h` turned `angle` about its centre `pin`.
        let (s, c) = angle.sin_cos();
        let (ex, ey) = ((w * c).abs() / 2.0 + (h * s).abs() / 2.0, (w * s).abs() / 2.0 + (h * c).abs() / 2.0);
        Bounds { x0: pin.0 - ex, x1: pin.0 + ex, y0: pin.1 - ey, y1: pin.1 + ey }
    }

    /// The box of two points.
        Bounds { x0: a.0.min(b.0), x1: a.0.max(b.0), y0: a.1.min(b.1), y1: a.1.max(b.1) }
    }

        Bounds { x0: self.x0.min(o.x0), x1: self.x1.max(o.x1), y0: self.y0.min(o.y0), y1: self.y1.max(o.y1) }
    }
}

