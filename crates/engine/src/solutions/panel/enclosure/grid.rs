/// The width of the enclosure the stencil draws, in inches.
pub const WIDTH: f64 = 3.4;
/// The middle of the left and of the right column, from the left edge.
pub const COLUMNS: [f64; 2] = [1.06, 2.34];

/// An enclosure's spaces, where they are on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
    /// The enclosure's shape `ID`.
    pub id: u32,
    /// The lower left corner of its box, on the page.
    pub left: f64,
    pub bottom: f64,
    pub width: f64,
    pub height: f64,
    /// 8, 12 or 24.
    pub spaces: u32,
}

impl Grid {
    fn rows(&self) -> u32 {
        self.spaces / 2
    }

    fn scales(&self) -> (f64, f64) {
        (self.width / WIDTH, self.height / (FIXED_HEIGHT + ROW_PITCH * f64::from(self.rows())))
    }

    /// The middle of space `space` (from 1) on the page.
        let (sx, sy) = self.scales();
        let at = space.saturating_sub(1);
        let column = COLUMNS[usize::from(at % 2 == 1)];
        let down = FIRST_ROW + ROW_PITCH * f64::from(at / 2);
        (self.left + column * sx, self.bottom + self.height - down * sy)
    }

    /// The middle of a place: of its space, or between the two.
        let first = self.middle(place.first);
        if !place.double {
            return first;
        }
        let second = self.middle(place.first.saturating_add(2));
        (first.0, (first.1 + second.1) / 2.0)
    }

    /// Every place of one kind, by their lower numbers.
        let last = if double { self.spaces.saturating_sub(2) } else { self.spaces };
        (1..=last).map(move |first| Place { first, double })
    }

    /// The space whose middle is nearest `pin` among those within half a pitch of it in both directions, with the distance.
        let (sx, sy) = self.scales();
        let reach = ((COLUMNS[1] - COLUMNS[0]) / 2.0 * sx + SLACK, ROW_PITCH / 2.0 * sy + SLACK);
        let mut best: Option<(u32, f64)> = None;
        for space in 1..=self.spaces {
            let middle = self.middle(space);
            let (dx, dy) = ((pin.0 - middle.0).abs(), (pin.1 - middle.1).abs());
            if dx <= reach.0 && dy <= reach.1 {
                let distance = dx.hypot(dy);
                if best.is_none_or(|(_, d)| distance < d - SLACK) {
                    best = Some((space, distance));
                }
            }
        }
        best
    }
}

