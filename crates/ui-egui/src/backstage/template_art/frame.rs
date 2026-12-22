use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, vec2};


/// The size of the sheet the frame is designed on.
const SHEET: Vec2 = vec2(400.0, 300.0);
/// The sheet fitted into an area of the window.
#[derive(Clone, Copy, Debug)]

/// A rectangle of the sheet, as the x and y of its top left corner and then of its bottom right.
type R = (f32, f32, f32, f32);

impl Frame {
    /// The largest sheet of the frame's proportion that fits in `area`, centred in it; none when the area has no room or no finite size.
        let scale = (area.width() / SHEET.x).min(area.height() / SHEET.y);
        let pixel = if pixels_per_point > 0.0 { 1.0 / pixels_per_point } else { 0.0 };
        (area.is_finite() && scale > 0.0).then(|| Frame { origin: area.center() - SHEET * scale / 2.0, scale, pixel })
    }

        Rect::from_min_max(self.at((x0, y0)), self.at((x1, y1)))
    }

    /// A rounded corner of `radius` on the sheet.
        CornerRadius::same((radius * self.scale).round().clamp(0.0, 255.0) as u8)
    }

    /// A stroke `width` wide on the sheet, in `colour`, and never thinner than a pixel: a thinner line fades to grey and loses the design's ink.
        Stroke::new((width * self.scale).max(self.pixel), colour)
    }

    /// The ink's stroke, `width` wide on the sheet.
        self.stroke(width, folio::INK)
    }

    /// A line through `points`, square where it turns.
        painter.add(Shape::line(points.iter().map(|p| self.at(*p)).collect(), stroke));
    }

    /// A box with an ink outline `width` wide and nothing inside, its corners rounded by `radius`: what is under it shows.
        painter.rect_stroke(self.rect(rect), self.corner(radius), self.ink(width), StrokeKind::Middle);
    }

    /// A filled box with an outline, its corners rounded by `radius`.
        painter.rect(self.rect(rect), self.corner(radius), fill, self.ink(LINE), StrokeKind::Middle);
    }

    /// A filled circle with an outline.
        painter.circle(self.at(centre), radius * self.scale, fill, self.ink(LINE));
    }

    /// A filled polygon with no outline, its points clockwise on the screen.
        painter.add(Shape::convex_polygon(points.iter().map(|p| self.at(*p)).collect(), fill, Stroke::NONE));
    }

    /// A connector through `points` with an arrowhead at its last point, pointing as its last stretch does.
        const LENGTH: f32 = 9.0;
        const HALF_WIDTH: f32 = 4.75;
        let [.., before, tip] = points else { return };
        let (before, tip) = (vec2(before.0, before.1), vec2(tip.0, tip.1));
        let along = (tip - before).normalized();
        let base = tip - along * LENGTH;
        let side = along.rot90() * HALF_WIDTH;
        // The line stops at the head's base, so that its square end does not show past the point.
        let mut line: Vec<P> = points[..points.len() - 1].to_vec();
        line.push((base.x, base.y));
        self.path(painter, &line, self.ink(LINE));
        let pair = |v: Vec2| (v.x, v.y);
        self.polygon(painter, &[pair(tip), pair(base - side), pair(base + side)], folio::INK);
    }
}

