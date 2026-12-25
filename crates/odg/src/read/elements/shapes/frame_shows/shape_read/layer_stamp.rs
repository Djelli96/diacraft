//! The stamp of the layer name that a shape's element holds.

use std::collections::HashMap;

use diacraft_doc::{Shape, Sheet, stamp_cells};

use crate::read::values::names::{Attrs, Ns};

/// Stamps the held `draw:layer` by `LayerMember` where the element's layer gave that cell its first number (the Frame row): the model writer, which
/// has no file to compare with, then gives the shape the name that layer has now.
pub(super) fn stamp_layer(attrs: &Attrs<'_>, layers: &HashMap<String, u32>, sheet: &Sheet, shape: &mut Shape) {
    let named = attrs.peek(Ns::Draw, "layer").and_then(|layer| layers.get(layer).copied());
    let first = sheet.cell("LayerMember").and_then(|c| c.value.as_ref()).and_then(|v| v.text().split(';').next()?.trim().parse::<u32>().ok());
    if named.is_none() || named != first {
        return;
    }
    let stamp = stamp_cells(sheet, &["LayerMember"]);
    for held in shape.ext.make_mut().odf.held.iter_mut().filter(|held| held.attrs.get("draw:layer").is_some()) {
        held.stamp = Some(stamp);
    }
}
