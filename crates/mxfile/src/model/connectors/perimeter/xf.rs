/// How a point of a shape's own box is carried to the page, and back: the box's centre on the page, its size, the turn (degrees clockwise on the page) and the shape's own mirrors.
#[derive(Clone, Copy, Debug, PartialEq)]
}

impl Xf {
    /// A point of the box (px from its top-left corner, y down) on the page: mirrored within the box, then turned about its centre.
        let (mut x, mut y) = (local.x - self.w * 0.5, local.y - self.h * 0.5);
        if self.flip.0 {
            x = -x;
        }
        if self.flip.1 {
            y = -y;
        }
        let r = turn(Pt { x, y }, self.rotation);
        Pt { x: clamp_px(self.centre.x + r.x), y: clamp_px(self.centre.y + r.y) }
    }

    /// A point of the page as a point of the box: [`Xf::to_page`] undone.
        let r = turn(Pt { x: page.x - self.centre.x, y: page.y - self.centre.y }, -self.rotation);
        let (mut x, mut y) = (r.x, r.y);
        if self.flip.0 {
            x = -x;
        }
        if self.flip.1 {
            y = -y;
        }
        Pt { x: x + self.w * 0.5, y: y + self.h * 0.5 }
    }

    /// A direction of the box (y down) turned to the page: mirrored, then turned. A direction is a vector, so it has no centre to turn about.
        let (x, y) = (if self.flip.0 { -dx } else { dx }, if self.flip.1 { -dy } else { dy });
        let r = turn(Pt { x, y }, self.rotation);
        (r.x, r.y)
    }
}
