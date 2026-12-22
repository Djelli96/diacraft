/// What the picture reaches past the paper, as a share of the page's size, on each side.
const REACH: f64 = 0.2;
/// The tallest the picture is, in points.
const MAX_H: f32 = 190.0;
/// The picture's place on the screen and in the page: inches of the page (y up) on one side, points (y down) on the other.
#[derive(Clone, Copy, Debug)]
    pub thumb: Rect,
    /// The lower left corner of what the picture shows, in inches.
    /// Points to one inch in the picture.
    pub k: f64,
}

impl Map {
    /// The map of a page of `page` inches into at most `room` points across and `MAX_H` high, with the reach of the paper round it. `None` when there is no room.
        let (w, h) = (page.0 * (1.0 + 2.0 * REACH), page.1 * (1.0 + 2.0 * REACH));
        if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) || room < 8.0 {
            return None;
        }
        let k = (f64::from(room) / w).min(f64::from(MAX_H) / h);
        let thumb = Rect::from_min_size(left_top, vec2((w * k) as f32, (h * k) as f32));
        Some(Map { thumb, origin: (-page.0 * REACH, -page.1 * REACH), k })
    }

        pos2(self.thumb.left() + ((p.0 - self.origin.0) * self.k) as f32, self.thumb.bottom() - ((p.1 - self.origin.1) * self.k) as f32)
    }

    /// The rectangle of the part of the page `view` shows in a drawing area `area`, in the picture (not cut).
        let ((x0, y0), (x1, y1)) = view.visible(area);
        Rect::from_two_pos(self.thumb_point((x0, y1)), self.thumb_point((x1, y0)))
    }
}

