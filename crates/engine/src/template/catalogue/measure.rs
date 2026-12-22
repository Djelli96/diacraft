
/// A page length in its observed display unit, or a unitless numeric cell.
#[derive(Clone, Copy, Debug)]
pub struct Measure(pub f64, pub Option<Unit>);

impl Measure {
    pub fn internal(self) -> f64 {
        self.1.map_or(self.0, |unit| unit.to_internal(self.0))
    }
}
