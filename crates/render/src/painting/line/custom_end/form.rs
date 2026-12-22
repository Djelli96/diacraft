/// How far from the pin a coordinate of a sized end may be, in paper inches: past it the end is one the line's size cannot draw.
const MOST_REACH: f64 = 1.0e7;
/// How an end is sized: what the drawing is multiplied by to be in paper inches (inches of the master to inches of paper).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Sizing {
    /// The weight is 0, so the alignment box has no height: nothing is drawn, and nothing is said.
    Nothing,
    /// The drawing is multiplied by this.
    By(f64),
}

/// A master's drawing in its own inches, with the pin on the origin and the x axis along the way the master points, before it is sized.
#[derive(Clone, Debug)]
pub(crate) struct Form {
    /// The height of the master's alignment box, in inches: what an unscaled end is as tall as the weight by.
    pub box_height: f64,
    /// The rows of geometry the build made (the frame counts them against its own).
    pub rows: usize,
}

impl Form {
    /// The factor that sizes this end for a line of `weight` paper inches at size class `size` on a page of `page_scale` paper inches to a drawing inch:
    /// `Err(Unusable)` for a box with no height (an unscaled end cannot be sized by it) and for a factor that is no number a drawing can hold.
    pub(crate) fn sizing(&self, size: i64, weight: f64, page_scale: f64) -> Result<Sizing, Refusal> {
        let factor = if self.scaled {
            page_scale
        } else {
            if weight <= 0.0 {
                return Ok(Sizing::Nothing);
            }
            if !(self.box_height.is_finite() && self.box_height > 0.0) {
                return Err(Refusal::Unusable);
            }
        };
        if factor.is_finite() && factor > 0.0 { Ok(Sizing::By(factor)) } else { Err(Refusal::Unusable) }
    }

    /// The end sized by `factor`: its drawing in paper inches, with the trim a turning end makes (where the drawing's back is behind the pin). `None` when the drawing is not one the
    /// line's size can hold (a coordinate no number, or past [`MOST_REACH`]).
    pub(crate) fn sized(&self, factor: f64) -> Option<CustomEnd> {
        let scale = Affine::scale(factor);
        let (fill, strokes) = (scale * self.fill.clone(), scale * self.stroke.clone());
        let parts: Vec<EndPart> = self.parts.iter().map(|p| p.scaled(factor)).collect();
        let paths = [&fill, &strokes].into_iter().chain(parts.iter().flat_map(|p| [&p.fill, &p.stroke]));
        let boxes = paths.filter(|p| !p.is_empty()).map(|p| p.bounding_box()).reduce(|a, b| a.union(b))?;
        if ![boxes.x0, boxes.y0, boxes.x1, boxes.y1].iter().all(|c| c.is_finite() && c.abs() <= MOST_REACH) {
            return None;
        }
        // The shaft is cut where the drawing's back is: the farthest the geometry reaches behind the pin (the project rule), and not at all for an upright end.
        let trim = if self.upright { 0.0 } else { (-boxes.x0).max(0.0) };
        if !parts.iter().all(|p| p.width.is_finite() && p.width <= MOST_REACH) {
            return None;
        }
        Some(CustomEnd { fill, strokes, parts, upright: self.upright, trim })
    }
}

