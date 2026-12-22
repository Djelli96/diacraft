
/// How closely the path library refits the pieces it makes, in twips: a hundred-and-fiftieth of a pixel.
pub(crate) const PRECISION: f64 = 0.1;


/// The booleans a picture has spent, and the layers and runs of text its see-through fills have looked at.
#[derive(Default)]
impl Budget {
    /// Whether a see-through fill may still look at a layer or a run of text, and the look counted.
        self.visits = self.visits.saturating_add(1);
        self.visits <= MAX_SCENE_VISITS
    }

    /// Whether anything is left to cut with: booleans, their work, and looks.
        self.cuts >= MAX_CUTS || self.work >= MAX_CUT_WORK || self.visits >= MAX_SCENE_VISITS
    }

    /// `a` (by `ar`) `op` `b` (by `br`), within the caps: a path whose contours fill the same by either rule.
        let n = a.elements().len().saturating_add(b.elements().len());
        if self.cuts >= MAX_CUTS || n > MAX_CUT_ELEMENTS || self.work.saturating_add(n as u64) > MAX_CUT_WORK {
            return Err(NotCut);
        }
        self.cuts += 1;
        self.work = self.work.saturating_add(n as u64);
    }
}

/// The path library's limits for one boolean of the writer: the elements of [`MAX_CUT_ELEMENTS`] and their outlines, and about 4 ms of sweep
/// (the caps of the see-through cut, and the unions).
pub(crate) fn path_limits() -> Limits {
