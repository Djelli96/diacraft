
const EDGE_REACH: f32 = 6.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Near,
    Far,
}

#[derive(Clone, Copy)]
        if !page.is_finite() || !page.expand(EDGE_REACH).contains(at) {
            return None;
        }
        let edge = |at: f32, near: f32, far: f32| {
            let (a, b) = ((at - near).abs(), (at - far).abs());
            (a.min(b) <= EDGE_REACH).then_some(if a <= b { Side::Near } else { Side::Far })
        };
        // Y is up in paper coordinates: the near edge is the bottom rather than the top.
        let result = Self { x: edge(at.x, page.left(), page.right()), y: edge(at.y, page.bottom(), page.top()) };
        (result.x.is_some() || result.y.is_some()).then_some(result)
    }

        match (self.x, self.y) {
            (Some(x), Some(y)) if x == y => CursorIcon::ResizeNeSw,
            (Some(_), Some(_)) => CursorIcon::ResizeNwSe,
            (Some(_), None) => CursorIcon::ResizeHorizontal,
            _ => CursorIcon::ResizeVertical,
        }
    }

        let one = |old: f64, change: f64, side| match side {
            Some(Side::Near) => {
                let size = (old - change).clamp(MIN_PAGE_INCHES, MAX_PAGE_INCHES);
                (old - size, size)
            }
            Some(Side::Far) => (0.0, (old + change).clamp(MIN_PAGE_INCHES, MAX_PAGE_INCHES)),
            None => (0.0, old),
        };
        let (x, w) = one(before.0, delta.0, self.x);
        let (y, h) = one(before.1, delta.1, self.y);
        Dimensions { origin: (x, y), size: (w, h) }
    }
}

