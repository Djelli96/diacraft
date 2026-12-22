
use diacraft_color::Rgba;
use kurbo::{Affine, Point, Rect, Vec2};


/// The side of a box, as a share of the other, under which it has no unit square to lay a linear gradient out in: a straight line's box, whose height is
/// 0 or only rounding noise.
const NO_EXTENT: f64 = 1.0e-9;

/// What a gradient fill is drawn with.
pub(crate) enum GradFill {
    /// A paint, with the transform that takes its geometry to paper inches.
    Paint { paint: Paint, paint_transform: Affine },
    /// Nested rectangles in a unit square, outermost first, each with its colour, and the transform from that square to paper inches.
    Bands { rects: Vec<(Rect, Rgba)>, unit_to_paper: Affine },
    /// One colour: a gradient with a single stop, or a box with no extent.
    Flat(Rgba),
}

/// The origin of a radial or rectangular gradient as shares of the box from its lower left.
fn origin(dir: u8) -> (f64, f64) {
    match dir {
        1 | 8 => (1.0, 0.0),
        2 | 9 => (0.0, 0.0),
        4 => (0.5, 0.0),
        5 => (0.5, 1.0),
        6 | 11 => (1.0, 1.0),
        7 | 12 => (0.0, 1.0),
        // 3 and 10 are the centre, and 13 paints as 10.
        _ => (0.5, 0.5),
    }
}

/// The colour at `t` in 0 to 1: stops hold their colour beyond the ends, and the blend is straight.
pub(crate) fn colour_at(stops: &[Stop], t: f64) -> Rgba {
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return Rgba::TRANSPARENT;
    };
    if t <= first.pos {
        return first.color;
    }
    if t >= last.pos {
        return last.color;
    }
    for pair in stops.windows(2) {
        if let [a, b] = pair
            && t >= a.pos
            && t <= b.pos
        {
            let span = b.pos - a.pos;
            return if span <= 0.0 { b.color } else { a.color.lerp(b.color, (t - a.pos) / span) };
        }
    }
    last.color
}

/// A gradient over `kind` with these stops. A target holds it beyond the ends and blends the straight bytes, not the premultiplied
/// ones.
fn with_stops(kind: GradientKind, stops: &[Stop]) -> Gradient {
    Gradient { kind, stops: stops.iter().map(|s| GradientStop { offset: s.pos, color: s.color }).collect() }
}
fn linear_rate(angle: f64, w: f64, h: f64, square_bands: bool) -> Option<Vec2> {
    let (cos, sin) = (angle.cos(), GRADIENT_ANGLE_SIGN * angle.sin());
    let rate = if !square_bands && w.min(h) > w.max(h) * NO_EXTENT {
        Vec2::new(cos / w, sin / h)
    } else {
        // Square bands, and a box with no unit square: the stops run over the box's extent along the direction.
        let length = w * cos.abs() + h * sin.abs();
        Vec2::new(cos / length, sin / length)
    };
    let steep = rate.hypot2();
    (steep.is_finite() && steep > 0.0).then_some(rate)
}

/// The fill for `spec` over the box `frame_box` of a frame that `frame_to_paper` takes to paper inches.
pub(crate) fn build(spec: &GradientSpec, frame_box: Rect, frame_to_paper: Affine) -> GradFill {
    let Some(only) = spec.stops.first() else {
        return GradFill::Flat(Rgba::TRANSPARENT);
    };
    let (w, h) = (frame_box.width(), frame_box.height());
    if spec.stops.len() == 1 || !(w.is_finite() && h.is_finite()) || (spec.dir != 0 && (w <= 0.0 || h <= 0.0)) {
        return GradFill::Flat(only.color);
    }
    match spec.dir {
        0 => {
            let Some(rate) = linear_rate(spec.angle, w, h, spec.square_bands) else {
                return GradFill::Flat(only.color);
            };
            // A linear gradient from `c - half` to `c + half` is 0.5 at the box's centre and grows by `rate` for each unit of the frame.
            let half = rate / (2.0 * rate.hypot2());
            let c = frame_box.center();
            let g = with_stops(GradientKind::Linear { start: c - half, end: c + half }, &spec.stops);
            GradFill::Paint { paint: Paint::Gradient(g), paint_transform: frame_to_paper }
        }
        1..=7 => {
            let (ou, ov) = origin(spec.dir);
            let reach = (ou.max(1.0 - ou)).hypot(ov.max(1.0 - ov));
            let unit_to_frame = Affine::translate((frame_box.x0, frame_box.y0)) * Affine::scale_non_uniform(w, h);
            let g = with_stops(GradientKind::Radial { center: Point::new(ou, ov), radius: reach }, &spec.stops);
            GradFill::Paint { paint: Paint::Gradient(g), paint_transform: frame_to_paper * unit_to_frame }
        }
        _ => {
            let (ou, ov) = origin(spec.dir);
            let (ru, rv) = (ou.max(1.0 - ou), ov.max(1.0 - ov));
            let n = RECT_GRADIENT_BANDS;
            let rects = (0..n)
                .rev()
                .map(|k| {
                    let t_hi = (k + 1) as f64 / n as f64;
                    let t_mid = (k as f64 + 0.5) / n as f64;
                    let rect = Rect::new(ou - t_hi * ru, ov - t_hi * rv, ou + t_hi * ru, ov + t_hi * rv);
                    (rect, colour_at(&spec.stops, t_mid))
                })
                .collect();
            let unit_to_frame = Affine::translate((frame_box.x0, frame_box.y0)) * Affine::scale_non_uniform(w, h);
            GradFill::Bands { rects, unit_to_paper: frame_to_paper * unit_to_frame }
        }
    }
}

#[cfg(test)]
