/// What a fill is, written as a display form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fill {
    Gradient(GradientKey),
    /// A hatch, and the colour of its ground (`0xRRGGBB`).
    Hatch(HatchKey, u32),
    /// A stipple, as the one flat colour it is drawn in (`0xRRGGBB`).
    Stipple(u32),
    /// A custom fill pattern's tile: the picture's definition, how it covers the fill, and its size in thousandths of an inch.
    Tile {
        def: TileDef,
impl Fill {
    /// The attributes of the style that say the fill, after `draw:fill` and the names it takes out (`stylemap::fill_ops`).
    pub(crate) fn ops(&self) -> Vec<Op> {
                ops.push(op("fill-gradient-name", Val::Text(g.name())));
                ops
            }
            Fill::Hatch(h, ground) => {
                ops.push(op("fill-hatch-name", Val::Text(h.name())));
                ops.push(op("fill-hatch-solid", Val::Text("true".to_owned())));
                ops.push(op("fill-color", Val::Text(format!("#{}", hex6(*ground)))));
                ops
            }
            Fill::Stipple(mix) => {
                ops.push(op("fill-color", Val::Text(format!("#{}", hex6(*mix)))));
                ops
            }
            // The tile's picture, repeated, centred or stretched; its size on paper for the first two (a stretched one takes the fill's).
            Fill::Tile { def, repeat, width, height } => {
                    ops.push(op("fill-image-width", Val::Length(f64::from(*width) / 1000.0)));
                    ops.push(op("fill-image-height", Val::Length(f64::from(*height) / 1000.0)));
                }
                ops
            }
        };
        // An attribute is taken out and set again in one edit: taking it out first would make two edits of the same bytes in a style that has it.
        let set: Vec<&'static str> = ops.iter().filter(|o| o.val != Val::Remove).map(|o| o.local).collect();
        ops.retain(|o| o.val != Val::Remove || !set.contains(&o.local));
        ops
    }

    /// Whether the fill is a gradient.
    pub(crate) fn is_gradient(&self) -> bool {
        matches!(self, Fill::Gradient(_))
    }
}

