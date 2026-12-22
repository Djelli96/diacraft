
/// A solid of the scene: its own box (hundredths of a millimetre) and the map of its own terms.
#[derive(Clone, Debug)]
pub(crate) struct Solid {
impl Solid {
    /// The solid's own box carried by its own terms and boxed again upright.
        extent3(corners(self.lo, self.hi).into_iter().map(|c| self.map.apply(c)))
    }
}

