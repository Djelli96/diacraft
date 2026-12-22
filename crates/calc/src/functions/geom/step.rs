}

impl Step {
    fn flipped(&self, v: (f64, f64)) -> (f64, f64) {
        (if self.flip_x { -v.0 } else { v.0 }, if self.flip_y { -v.1 } else { v.1 })
    }

    fn turn(angle: f64, v: (f64, f64)) -> (f64, f64) {
        let (s, c) = angle.sin_cos();
        (v.0 * c - v.1 * s, v.0 * s + v.1 * c)
    }

    /// From the shape's frame to its parent's.
    pub(crate) fn up(&self, p: (f64, f64)) -> (f64, f64) {
        let v = self.flipped((p.0 - self.loc.0, p.1 - self.loc.1));
        let t = Step::turn(self.angle, v);
        (t.0 + self.pin.0, t.1 + self.pin.1)
    }

    /// From the parent's frame to the shape's.
        let t = Step::turn(-self.angle, (p.0 - self.pin.0, p.1 - self.pin.1));
        let v = self.flipped(t);
        (v.0 + self.loc.0, v.1 + self.loc.1)
    }

    /// A direction up one step: the flips and the turn, with no pin.
