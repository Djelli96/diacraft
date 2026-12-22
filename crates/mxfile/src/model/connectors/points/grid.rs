
/// How near an end must be to a row's place to be glued to the row, in px.

/// The rows of one shape that a fixed end may be glued to, by where they are on the page, and the ones the reader added.
    spots: HashMap<(i64, i64), Vec<(u32, Pt)>>,
}

impl Grid {
    /// The grid of a shape with `base` rows of its own, carried to the page by `xf` (`w` and `h` in px).
        let mut grid = Grid { base: base.count(), added: Vec::new(), spots: HashMap::new() };
        for k in 0..base.count() {
            if let Some(local) = base.local(k, xf.w, xf.h) {
                let page = xf.to_page(local);
                grid.index(u32::try_from(k).unwrap_or(u32::MAX), page);
            }
        }
        grid
    }

    /// Keeps the rows of a cell in section order, including rows added after the grid was built.
    fn index(&mut self, ix: u32, page: Pt) {
        self.spots.entry(cell_of(page)).or_insert_with(|| Vec::with_capacity(1)).push((ix, page));
    }

    /// The nearest row within [`WITHIN`] px of `p` in the nine cells round it, with each candidate charged before the comparison.
        let (cx, cy) = cell_of(p);
        let mut best: Option<(f64, u32, Pt)> = None;
        for dx in -1..=1i64 {
            for dy in -1..=1i64 {
                let Some(rows) = self.spots.get(&(cx.saturating_add(dx), cy.saturating_add(dy))) else { continue };
                reading.charge(Unit::ModelItems, u64::try_from(rows.len()).unwrap_or(u64::MAX))?;
                for &(ix, at) in rows {
                    let d = (at.x - p.x).hypot(at.y - p.y);
                    if d <= WITHIN + 1.0e-9 && best.is_none_or(|(least, _, _)| d < least) {
                        best = Some((d, ix, at));
                    }
                }
            }
        }
        Ok(best.map(|(_, ix, at)| (ix, at)))
    }

    /// Whether another row fits in the section.
        self.base.saturating_add(self.added.len()) < MAX_ROWS_PER_SECTION
    }

    /// Adds a row at `local` (px in the box, y down), which is `page` on the page: its `IX`.
        let ix = u32::try_from(self.base.saturating_add(self.added.len())).unwrap_or(u32::MAX);
        self.added.push(Added { at: local });
        self.index(ix, page);
        ix
    }
}

/// The number of the half px cell that `v` px is in: the places of the page are within the cap of a coordinate, 10^7 px, so it is within 2 * 10^7; anything else is held to a range an
/// integer holds, and a number that is no number is cell 0.
fn cell_index(v: f64) -> i64 {
    let n = (v / WITHIN).floor();
    if n.is_finite() {
        // Held within the range of an integer first, so the cast cannot saturate.
        n.clamp(-9.0e15, 9.0e15) as i64
    } else {
        0
    }
}

/// Where a place of the page is, as a key of the grid: the half px cell it is in.
fn cell_of(p: Pt) -> (i64, i64) {
    (cell_index(p.x), cell_index(p.y))
}
