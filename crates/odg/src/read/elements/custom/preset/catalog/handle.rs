
/// A draggable adjust handle (the yellow dot). `pos = origin + dir * value`; dragging projects
/// the pointer onto `dir`. An `angle` handle instead measures the pointer's angle about `origin`
/// (1/60 000 degree, y down, 0° at +x).
#[derive(Clone, Debug, PartialEq)]
pub struct Handle {
    pub index: usize,
    pub pos: Point,
    pub origin: Point,
    pub dir: Vec2,
    pub min: f64,
    pub max: f64,
    pub angle: bool,
}

impl Handle {
        Handle { index, pos: origin + dir * value, origin, dir, min, max, angle: false }
    }
    /// An angle handle on the `rx`×`ry` ellipse around `center` at visual angle `value`.
        let t = vis(value / 60000.0, rx, ry).to_radians();
        let pos = Point::new(center.x + rx * t.cos(), center.y + ry * t.sin());
        Handle { index, pos, origin: center, dir: Vec2::ZERO, min: 0.0, max: 21600000.0, angle: true }
    }
