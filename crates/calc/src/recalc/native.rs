/// The evaluator of this crate: [`Evaluator::evaluate_cell`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Native;

impl Calculator for Native {
    fn calculate(&mut self, ev: &mut Evaluator<'_, '_>, at: &CellAddress) -> Arc<CellEval> {
        ev.evaluate_cell(at)
    }
