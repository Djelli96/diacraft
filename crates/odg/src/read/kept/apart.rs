//! What the markup of a shape says of its look that the shape's own cells do not stand for, and that is therefore not kept beside them.

use diacraft_doc::HeldGroup;

use crate::ext::names::Gone;
use crate::ext::payload::Tier2;

/// The cell that tells, for each group of the look, that a shape has it from its theme: DiaCraft's data says that the shape does not hold it, and the markup says its value for other programs.
const TELLS: [(&str, HeldGroup); 6] = [
    ("FillForegnd", HeldGroup::Fill),
    ("LineColor", HeldGroup::Line),
    ("BeginArrow", HeldGroup::LineEnds),
    ("EndArrow", HeldGroup::LineEnds),
    ("ShdwPattern", HeldGroup::Shadow),
    ("VerticalAlign", HeldGroup::Text),
];

/// What of the markup's look the shape's cells do not stand for, as DiaCraft's data says it once what another program changed is taken out of it.
#[derive(Debug, Default)]
pub(crate) struct Apart {
    /// The data carried the rows of the shape's `FillGradient`, or says that the shape does not hold the switch of the gradient, as one that has a fill color of its own under the gradient of its theme:
    /// the cells are not the stand-in the reader made of the gradient.
    pub(crate) gradient: bool,
    /// The groups whose values are the theme's. **They are not kept as the shape's own**: a value kept is good while the cells it stands beside are as they were, and the shape holds none, so it would be
    /// written again after another theme, on a copy of the shape and in a file made from the drawing.
    of_the_theme: Vec<HeldGroup>,
}

impl Apart {
    pub(crate) fn of(tier2: &Tier2) -> Apart {
        let gone = |name: &str| tier2.gone.iter().any(|gone| matches!(gone, Gone::Cell(cell) if cell == name));
        Apart {
            gradient: gone("FillGradientEnabled") || tier2.sections.iter().any(|section| section.name.as_str() == "FillGradient"),
            of_the_theme: TELLS.into_iter().filter(|(name, _)| gone(name)).map(|(_, group)| group).collect(),
        }
    }

    /// Whether the theme gives the look of `group`.
    pub(crate) fn is_of_the_theme(&self, group: HeldGroup) -> bool {
        self.of_the_theme.contains(&group)
    }

    /// Whether the theme gives the shape its look at all, and so the rows of its text what they do not say.
    pub(crate) fn has_a_theme(tier2: &Tier2) -> bool {
        !Apart::of(tier2).of_the_theme.is_empty()
    }
}
