//! The gradient a shape's fill is, for the writer to name in the shape's style: the rows of the shape, its master, its style or its theme, or a fill pattern of 25 to 40.

use std::mem::size_of;

use diacraft_doc::{CellAddr, SheetRef};
use diacraft_odg::ShownGradient;

use super::super::Work;
use crate::formatting::{GradientTarget, LookReader, look_gradient};

/// The cells and rows a gradient is read from: ten stops of three cells, and its layout.
const STEPS: u64 = 40;

/// The gradient the fill of the shape at `at` is, `None` for any other fill.
pub(super) fn gradient_shown(look: &LookReader<'_, '_>, at: &SheetRef, work: &mut Work) -> Result<Option<ShownGradient>, String> {
    work.tick(2)?;
    let number = |name: &str| look.num(at, &CellAddr::direct(name), 0.0);
    let pattern = number("FillPattern").round();
    if pattern == 0.0 || (!(25.0..=40.0).contains(&pattern) && number("FillGradientEnabled") == 0.0) {
        return Ok(None);
    }
    work.tick(STEPS)?;
    Ok(look_gradient(look, at, GradientTarget::Fill).map(|gradient| ShownGradient {
        dir: gradient.dir,
        angle: gradient.angle.to_radians(),
        stops: gradient
            .stops
            .iter()
            .map(|stop| ((u32::from(stop.colour.0) << 16) | (u32::from(stop.colour.1) << 8) | u32::from(stop.colour.2), stop.position))
            .collect(),
    }))
}

/// The bytes one takes in the map: its place, in a table that may be half empty, and its stops.
pub(super) fn bytes(gradient: &ShownGradient) -> u64 {
    let entry = 2 * size_of::<((u32, u32), ShownGradient)>();
    entry.saturating_add(gradient.stops.capacity().saturating_mul(size_of::<(u32, f64)>())) as u64
}
