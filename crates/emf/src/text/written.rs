    pub(crate) color: Rgba,
}

impl Written {
    /// The UTF-16 units of all its pieces.
    pub(crate) fn units(&self) -> usize {
        self.pieces.iter().map(|p| p.units.len()).sum()
    }

    /// A box in twips that holds every letter, however the run is turned: about each piece's reference point, its advances and an em on
    /// every side. The pieces and the height are in the run's units, which the box takes back to twips.
        let unit = f64::from(self.unit);
        let em = f64::from(self.key.height.unsigned_abs()) * unit;
        let mut out: Option<Rect> = None;
        for p in &self.pieces {
            let reach = p.advances.iter().map(|a| f64::from(a.unsigned_abs())).sum::<f64>() * unit + em;
            let (x, y) = (f64::from(p.at[0]) * unit, f64::from(p.at[1]) * unit);
            let r = Rect::new(x - reach, y - reach, x + reach, y + reach);
            out = Some(out.map_or(r, |o| o.union(r)));
        }
        out.unwrap_or(Rect::ZERO)
    }

    /// Each piece's band, what the covers must hold for the run to be hidden (*Text a cover hides*): its four corners in twips,
    /// in the run's own frame. Along the baseline it runs from half an em before the reference point to half an em past the piece's end, or
    /// from a glyph's place that lies before the point or past the end; across it, one em on each side. It is far tighter than the box of the
    /// run ([`Self::bbox`]), which holds the run however it turns.
    pub(crate) fn bands(&self) -> Vec<[Point; 4]> {
        // The pieces and the height are in the run's units, the bands in twips.
        let unit = f64::from(self.unit);
        let em = f64::from(self.key.height.unsigned_abs()) * unit;
        // The font's angle is counterclockwise as seen, and y runs down.
        let (sin, cos) = (f64::from(self.key.escapement) * std::f64::consts::PI / 1800.0).sin_cos();
        let (along, across) = (Vec2::new(cos, -sin), Vec2::new(sin, cos));
        self.pieces
            .iter()
            .map(|p| {
                // A glyph's place is the sum of the advances before it, and the end the sum of them all.
                let (mut place, mut lo, mut hi) = (0i64, 0i64, 0i64);
                for a in &p.advances {
                    (lo, hi) = (lo.min(place), hi.max(place));
                    place = place.saturating_add(i64::from(*a));
                }
                hi = hi.max(place);
                let (lo, hi) = (lo as f64 * unit - em / 2.0, hi as f64 * unit + em / 2.0);
                let at = Point::new(f64::from(p.at[0]) * unit, f64::from(p.at[1]) * unit);
                let corner = |a: f64, c: f64| at + along * a + across * c;
                [corner(lo, -em), corner(hi, -em), corner(hi, em), corner(lo, em)]
            })
            .collect()
    }
}

