
/// A subpath flattened: its points and the length along it to each.
        self.at.last().copied().unwrap_or(0.0)
    }

    /// The point `s` along the line.
        let i = self.at.partition_point(|d| *d < s);
        if i == 0 {
            return self.points.first().copied().unwrap_or(Point::ZERO);
        }
        match (self.points.get(i - 1), self.points.get(i), self.at.get(i - 1), self.at.get(i)) {
            (Some(a), Some(b), Some(da), Some(db)) if db > da => a.lerp(*b, ((s - da) / (db - da)).clamp(0.0, 1.0)),
            _ => self.points.last().copied().unwrap_or(Point::ZERO),
        }
    }
}

