/// What the lengths of a card are worked out against: its width and height in drawing units, its unit, its capsule's radius and the drawing units to a paper inch.
#[derive(Clone, Copy, Debug)]
        let nominal = if family.tall { TALL } else { NOMINAL };
        Sizes { w, h, u: (w / nominal.0).min(h / nominal.1), r: w.min(h) * 0.5, k }
    }

        at.width * self.w + at.height * self.h + at.units * self.u + at.round * self.r
    }
}

