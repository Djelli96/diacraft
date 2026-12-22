/// The frame's size and units, and the view box, for turning quantities into cells.
#[derive(Clone, Copy)]
        if axis == Axis::X { "Width" } else { "Height" }
    }

    /// The share of the frame a view-box value on `axis` is (y flipped).
        match axis {
            Axis::X => (v - self.vb.left) / self.vb.width,
            Axis::Y => 1.0 - (v - self.vb.top) / self.vb.height,
        }
    }

    /// The expression for the share of a quantity with expression `e` (`(<E>-<L>)/<VW>` and `1-(<E>-<T>)/<VH>`).
        let (origin, extent) = if axis == Axis::X { (self.vb.left, self.vb.width) } else { (self.vb.top, self.vb.height) };
        let inner = if origin == 0.0 { e.to_owned() } else { format!("{e}-{}", cells::number(origin).text()) };
        let part = format!("{}/{}", paren(&inner), cells::number(extent).text());
        if axis == Axis::X { part } else { format!("1-{part}") }
    }
}

