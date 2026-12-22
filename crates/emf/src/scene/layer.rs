use kurbo::{BezPath, PathEl, Point, Rect, Shape as _, Stroke, StrokeOpts};

/// How finely a line's outline follows its curves, in twips (the tolerance).
const OUTLINE_TOLERANCE: f64 = 0.25;

/// The most elements a line's outline may be guessed to have before it is made: more, and the fill over it is its stopgap.
const OUTLINE_GUESS_PER_ELEMENT: usize = 8;
}

impl Layer {
    /// The area the layer covers, made the first time it is asked (a line's outline, then its clips laid on it), or `None` when it covers
    /// nothing.
        if let Area::NotYet(_) = &self.area {
            let Area::NotYet(shape) = std::mem::replace(&mut self.area, Area::Failed) else {
                return Err(NotCut);
            };
            self.area = Layer::make(shape, &self.clips, budget)?;
        }
        match &self.area {
            Area::Made(p, r) => Ok(Some((p, *r))),
            Area::Failed => Err(NotCut),
            _ => Ok(None),
        }
    }

    fn make(shape: Shape, clips: &[Arc<ClipArea>], budget: &mut Budget) -> Result<Area, NotCut> {
        let (mut path, mut fill_rule) = match shape {
            Shape::Fill(p, even_odd) => (p, rule(even_odd)),
            Shape::Line(p, stroke) => {
                let guess = dashes_guess(&p, &stroke) * OUTLINE_GUESS_PER_ELEMENT as f64;
                if guess > MAX_CUT_ELEMENTS as f64 {
                    return Err(NotCut);
                }
                // A quarter of a twip, or a ten-millionth of the line's extent, so that the work stays bounded.
                let b = p.bounding_box();
                let extent = b.width().max(b.height()) + stroke.width;
                let tolerance = OUTLINE_TOLERANCE.max(extent * 1.0e-7);
                if !tolerance.is_finite() {
                    return Err(NotCut);
                }
                (kurbo::stroke(p.iter(), &stroke, &StrokeOpts::default(), tolerance), FillRule::NonZero)
            }
        };
        for clip in clips {
            path = budget.op(&path, fill_rule, &clip.path, rule(clip.even_odd), BoolOp::Intersect)?;
            fill_rule = FillRule::NonZero;
            if area_of(&path) < MIN_AREA {
                return Ok(Area::Nothing);
            }
        }
        if path.elements().is_empty() {
            return Ok(Area::Nothing);
        }
        Ok(Area::Made(path, fill_rule))
    }
}

/// At least as many elements as `stroke` makes of `path` when it is dashed: two for each mark of each period along the control polygons,
/// and a period more for each figure.
fn dashes_guess(path: &BezPath, stroke: &Stroke) -> f64 {
    let period: f64 = stroke.dash_pattern.iter().sum();
    if stroke.dash_pattern.is_empty() || !(period.is_finite() && period > 0.0) {
        return path.elements().len() as f64;
    }
    let (mut len, mut figures) = (0.0f64, 0.0f64);
    let (mut cur, mut start) = (Point::ZERO, Point::ZERO);
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                (cur, start) = (p, p);
                figures += 1.0;
            }
            PathEl::LineTo(p) => {
                len += cur.distance(p);
                cur = p;
            }
            PathEl::QuadTo(a, p) => {
                len += cur.distance(a) + a.distance(p);
                cur = p;
            }
            PathEl::CurveTo(a, b, p) => {
                cur = p;
            }
            PathEl::ClosePath => {
                len += cur.distance(start);
                cur = start;
            }
        }
    }
    let n = 2.0 * stroke.dash_pattern.len() as f64 * (len / period + figures);
    if n.is_finite() { n } else { f64::INFINITY }
