/// A position a run asks for, as far as it says.
#[derive(Clone, Copy, Debug, Default)]
        self.x.is_some() || self.y.is_some() || [self.dx, self.dy].into_iter().flatten().any(|d| d != 0.0)
    }

    /// `inner`'s positions over these.
        Ask { x: inner.x.or(self.x), y: inner.y.or(self.y), dx: inner.dx.or(self.dx), dy: inner.dy.or(self.dy), last: inner.last.or(self.last) }
    }
}

