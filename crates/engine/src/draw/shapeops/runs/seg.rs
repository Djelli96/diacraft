/// One segment of a run: a straight line to a point, or one cubic Bezier with its two control points and its end. Its start is where the segment before it ended.
#[derive(Clone, Copy, Debug, PartialEq)]
    Line(Point),
    Cubic(Point, Point, Point),
    /// A circular arc to the point (only Fit Curve makes one): `bow` is how far the arc's middle stands from the chord's, positive to the right of the way of travel.
    Arc {
        to: Point,
        bow: f64,
    },
}

impl Seg {
