use egui::{Align2, Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2};

        pos2(self.r.min.x + q.0 * self.r.width(), self.r.min.y + q.1 * self.r.height())
    }

    fn pts(&self, q: &[P]) -> Vec<Pos2> {
        q.iter().map(|q| self.pt(*q)).collect()
    }

    fn stroke(&self) -> Stroke {
        Stroke::new(self.w, self.ink)
    }

    fn acc_stroke(&self) -> Stroke {
        Stroke::new(self.w, self.acc)
    }

        self.p.line_segment([self.pt(a), self.pt(b)], self.stroke());
    }

        self.p.line_segment([self.pt(a), self.pt(b)], self.acc_stroke());
    }

        self.p.add(Shape::convex_polygon(self.pts(q), fill, self.stroke()));
    }

        let rr = Rect::from_two_pos(self.pt(a), self.pt(b));
        self.p.rect(rr, CornerRadius::same(1), fill, self.stroke(), StrokeKind::Inside);
    }

        let rr = Rect::from_two_pos(self.pt(a), self.pt(b));
        self.p.rect(rr, CornerRadius::same(1), self.acc, Stroke::NONE, StrokeKind::Inside);
    }

        self.p.circle(self.pt(c), radius * self.r.width(), fill, self.stroke());
    }

        self.p.circle_filled(self.pt(c), radius * self.r.width(), self.acc);
    }

        self.p.text(self.pt(c), Align2::CENTER_CENTER, s, theme::font(size * self.r.height()), colour);
    }

    /// Dashes along the outline of a rectangle.
        let rr = Rect::from_two_pos(self.pt(a), self.pt(b));
        let corners = [rr.left_top(), rr.right_top(), rr.right_bottom(), rr.left_bottom(), rr.left_top()];
        self.p.extend(Shape::dashed_line(&corners, self.stroke(), 2.4, 1.8));
    }

    /// A dashed straight line.
        self.p.extend(Shape::dashed_line(&[self.pt(a), self.pt(b)], self.stroke(), 2.4, 1.8));
    }

        let steps = 20;
        (0..=steps)
            .map(|i| {
                let a = from + (to - from) * i as f32 / steps as f32;
                (c.0 + rx * a.cos(), c.1 + ry * a.sin())
            })
            .collect()
    }
}

