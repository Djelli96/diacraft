}

impl TextLayer {
    /// Whether the covers kept after the run was written hold every one of its bands, so that it cannot show (*Text a cover
    /// hides*). A run found covered stays hidden; one found not covered is tested again only once a cover has been kept since.
        if self.tested >= covers.len() {
            return false;
        }
        self.tested = covers.len();
        let Some(over) = covers.get(self.first_cover..) else {
            return false;
        };
        self.hidden = self.bands.iter().all(|band| band_covered(band, layers, over, budget));
        self.hidden
    }
}

/// A run's band as a closed path of four straight sides.
fn band_path(band: &[Point; 4]) -> BezPath {
    let [a, b, c, d] = *band;
    let mut p = BezPath::new();
    p.move_to(a);
    p.line_to(b);
    p.line_to(c);
    p.line_to(d);
    p.close_path();
    p
}

/// Whether the covers `over` (indices into `layers`, bottom first) hold `band` together. They are taken from it from the top one down, by the
/// cut's difference, until less than [`MIN_AREA`] is left. Each cover looked at is a look, each difference a boolean of the picture's
/// budget. A cap spent or a refusal of the path library answers no: the run is then drawn again.
fn band_covered(band: &[Point; 4], layers: &mut [Layer], over: &[usize], budget: &mut Budget) -> bool {
    let mut left = band_path(band);
    let mut left_box = left.bounding_box();
    if !finite(left_box) {
        return false;
    }
    for &i in over.iter().rev() {
        if !budget.visit() {
            return false;
        }
        let Some(layer) = layers.get_mut(i) else {
            return false;
        };
        if !overlap(layer.bbox, left_box) {
            continue;
        }
        let (area, area_rule) = match layer.area(budget) {
            Ok(Some(area)) => area,
            Ok(None) => continue,
            Err(NotCut) => return false,
        };
        // A rectangle that holds all that is left takes it whole, with no boolean.
        if rectangle(area).is_some_and(|r| contains(r, left_box)) {
            return true;
        }
        let Ok(rest) = budget.op(&left, FillRule::NonZero, area, area_rule, BoolOp::Difference) else {
            return false;
        };
        if area_of(&rest) < MIN_AREA {
            return true;
        }
        left_box = rest.bounding_box();
        left = rest;
    }
    false
