        let frame = if ctx.quarter() { (ctx.h, ctx.w) } else { (ctx.w, ctx.h) };
        Space { w: drawing.w, h: drawing.h, fixed: drawing.fixed, frame, direction: ctx.direction, flip }
    }

    /// The place of the stencil's point `p`.
        if self.fixed {
            At { ku: 0.5, uu: p.0 - self.w / 2.0, kv: 0.5, uv: p.1 - self.h / 2.0 }
        } else {
            At { ku: p.0 / self.w, uu: 0.0, kv: p.1 / self.h, uv: 0.0 }
        }
    }

    /// The scale `MIN(Width*a, Height*b)` given as shares `x` of the built frame's width and `y` of its height, which are the box's height and width after a quarter turn.
        match self.direction {
            Direction::South | Direction::North => Scale { w: y, h: x },
            Direction::East | Direction::West => Scale { w: x, h: y },
        }
    }

    /// The scale of a fixed stencil: the smaller of the two ratios.
        if self.fixed { self.scale(1.0 / self.w, 1.0 / self.h) } else { Scale::NONE }
    }

    /// A place of the built frame as a point of the model, turned and mirrored, y up.
        let (mut x, mut y) = match self.direction {
            Direction::East => ((a.ku, a.uu), (a.kv, a.uv)),
            Direction::South => ((1.0 - a.kv, -a.uv), (a.ku, a.uu)),
            Direction::West => ((1.0 - a.ku, -a.uu), (1.0 - a.kv, -a.uv)),
            Direction::North => ((a.kv, a.uv), (1.0 - a.ku, -a.uu)),
        };
        if self.flip.0 {
            x = (1.0 - x.0, -x.1);
        }
        if self.flip.1 {
            y = (1.0 - y.0, -y.1);
        }
        Pnt { x: Coord { k: x.0, u: x.1 }, y: Coord { k: 1.0 - y.0, u: -y.1 } }
    }

        self.point(self.at(p))
    }

    /// A direction `d` of the stencil's space as a direction of the model, in px, y up.
        let (sx, sy) = if self.fixed {
            let s = (self.frame.0 / self.w).min(self.frame.1 / self.h);
            (s, s)
        } else {
            (self.frame.0 / self.w, self.frame.1 / self.h)
        };
        let (u, v) = (d.0 * sx, d.1 * sy);
        let (mut x, mut y) = match self.direction {
            Direction::East => (u, v),
            Direction::South => (-v, u),
            Direction::West => (-u, -v),
            Direction::North => (v, -u),
        };
        if self.flip.0 {
            x = -x;
        }
        if self.flip.1 {
            y = -y;
        }
        (x, -y)
    }

    /// The box's size in px, as the model has it: width and height.
        match self.direction {
            Direction::South | Direction::North => (self.frame.1, self.frame.0),
            Direction::East | Direction::West => self.frame,
        }
    }
}
