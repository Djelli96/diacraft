
/// The whole samples of the picture that covers a box.
}

impl Grid {
    /// The samples that cover `seen`, a box in points that is not empty: [`PIXELS_PER_POINT`] to a point, or fewer.
        // Coarser if it would be more than a frame's soft pixels or wider than the rasteriser takes; the walk's counts keep it under both.
        let side = f64::from(MAX_VIEW_SIDE);
        let (wide, high) = (seen.width() * PIXELS_PER_POINT, seen.height() * PIXELS_PER_POINT);
        let fit = (MAX_BLUR_PIXELS_PER_FRAME as f64 / (wide * high)).sqrt().min(side / wide).min(side / high).min(1.0);
        let density = PIXELS_PER_POINT * fit;
        let (x0, y0) = ((seen.x0 * density).floor(), (seen.y0 * density).floor());
        // Between 1 and the side, so the casts keep them.
        let width = ((seen.x1 * density).ceil() - x0).clamp(1.0, side) as u16;
        let height = ((seen.y1 * density).ceil() - y0).clamp(1.0, side) as u16;
        Grid { density, x0, y0, width, height }
    }
}

