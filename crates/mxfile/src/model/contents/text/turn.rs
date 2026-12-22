/// How the frame a label is placed in stands against the cell's box on the page: turned by whole quarter turns clockwise (a `direction` that turns the frame), and
/// mirrored by the frame's flips (`FlipX`, `FlipY`). A label stays where the file puts it on the page, so the pins of its block are the page's places carried into this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
}

impl Turn {
    /// Where a place of the label is in the frame, from the place on the page: shares of the cell's box from its middle, right and down positive. → shares of the frame's `Width` and `Height`
    /// from its lower left corner, right and up positive (the model's y is up), mirrored by the frame's flips, so that the label stays on the page where the place is.
        let (x, y) = match self.quarters % 4 {
            0 => (right, -down),
            1 => (down, right),
            2 => (-right, down),
            _ => (-down, -right),
        };
        (0.5 + if self.flip.0 { -x } else { x }, 0.5 + if self.flip.1 { -y } else { y })
    }

    /// Whether the frame's sides are the cell's swapped.
        self.quarters % 2 == 1
    }

    /// `TxtAngle`, in quarter turns held to above −2 and up to 2, for a label whose text runs level or, when `up`, from bottom to top: the frame's turn taken back, which counts the other way
    /// round under one flip.
        let quarters = i32::from(self.quarters) + i32::from(up);
        let signed = if self.flip.0 == self.flip.1 { quarters } else { -quarters };
        match signed.rem_euclid(4) {
            3 => -1,
            held => held,
        }
    }
}

