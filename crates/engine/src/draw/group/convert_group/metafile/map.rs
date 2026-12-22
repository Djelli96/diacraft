
/// From the units of a picture's frame to the pixels of the viewport its shapes are made in.
#[derive(Clone, Copy)]
        let (x, y) = (place.image.0 / picture.width, place.image.1 / picture.height);
        let map = Map { x: x * PX_PER_IN, y: y * PX_PER_IN, lengths: x.min(y) / place.per_inch * PX_PER_IN, scale: place.per_inch };
        [map.x, map.y, map.lengths, map.scale].iter().all(|n| n.is_finite() && *n > 0.0).then_some(map)
    }

    /// Whether what is drawn within `bounds` of the frame is within what a drawing holds.
        let most = MAX_COORD / 2.0 * PX_PER_IN;
        [bounds.x0 * self.x, bounds.x1 * self.x, bounds.y0 * self.y, bounds.y1 * self.y].iter().all(|n| n.abs() <= most)
    }
}
