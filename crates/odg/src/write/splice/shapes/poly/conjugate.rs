/// An ellipse as a centre and two conjugate half-diameters: the point at the parameter `t` is `centre + u cos t + v sin t` (the form of the renderer's arcs).
#[derive(Clone, Copy, Debug)]
}

impl Conjugate {
    /// The ellipse taken through `map`: an affine map takes an ellipse to an ellipse, and its half-diameters through its linear part.
        let linear = |(x, y): (f64, f64)| (map.a * x + map.c * y, map.b * x + map.d * y);
        PageEllipse { centre: map.apply(self.centre.x, self.centre.y), u: linear(self.u), v: linear(self.v) }
    }
}

