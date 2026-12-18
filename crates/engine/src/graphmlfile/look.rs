//! What a graph's labels and lines are to the page.

use diacraft_graphml::{Align, Dash, Label, Letters, Line};
use diacraft_text::style;

use crate::graphpage::{cells, lettering};

/// The line of an outline or of a connector.
pub(super) fn line(line: &Line) -> cells::Line {
    let pattern = match line.dash {
        None => 0,
        Some(Dash::Solid) => 1,
        Some(Dash::Dashed) => 2,
        Some(Dash::Dotted) => 3,
        Some(Dash::DashedDotted) => 4,
    };
    cells::Line { colour: line.colour, weight: line.width, pattern }
}

/// The paragraphs of a label, which all stand alike.
pub(super) fn paragraphs(label: Option<&Label>) -> Vec<lettering::Paragraph<'_>> {
    let Some(label) = label else { return Vec::new() };
    let align = match label.align {
        Align::Left => lettering::Align::Left,
        Align::Centre => lettering::Align::Centre,
        Align::Right => lettering::Align::Right,
    };
    label.lines.iter().map(|text| lettering::Paragraph { align, text }).collect()
}

/// How the text of a label is set. `None` for one the file says nothing of.
pub(super) fn letters(label: Option<&Label>) -> Option<lettering::Letters> {
    let Letters { family, size, bold, italic, underline, colour } = label?.letters.as_ref()?;
    let bit = |is_set: bool, bit: u8| if is_set { bit } else { 0 };
    let style = bit(*bold, style::BOLD) | bit(*italic, style::ITALIC) | bit(*underline, style::UNDERLINE);
    Some(lettering::Letters { family: family.clone(), style, size: *size, colour: *colour })
}
