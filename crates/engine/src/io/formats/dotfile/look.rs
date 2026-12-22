//! What a graph's labels and lines are to the page.

use diacraft_dot::look::{Letters, Line};
use diacraft_dot::{Align, Dash, Label};
use diacraft_text::style;

use crate::graphpage::{cells, lettering};

/// The line of an outline or of a connector. `shown` is whether the drawing shows it at all.
pub(super) fn line(line: &Line, shown: bool) -> cells::Line {
    let pattern = match line.dash.filter(|_| shown) {
        None => 0,
        Some(Dash::Solid) => 1,
        Some(Dash::Dashed) => 2,
        Some(Dash::Dotted) => 3,
    };
    cells::Line { colour: line.colour, weight: line.weight, pattern }
}

/// The paragraphs of a label.
pub(super) fn paragraphs(label: &Label) -> Vec<lettering::Paragraph<'_>> {
    let align = |align| match align {
        Align::Left => lettering::Align::Left,
        Align::Centre => lettering::Align::Centre,
        Align::Right => lettering::Align::Right,
    };
    label.paragraphs.iter().map(|paragraph| lettering::Paragraph { align: align(paragraph.align), text: &paragraph.text }).collect()
}

/// How the text of a label is set.
pub(super) fn letters(letters: &Letters) -> lettering::Letters {
    let font = &letters.font;
    let style = (if font.bold { style::BOLD } else { 0 }) | (if font.italic { style::ITALIC } else { 0 });
    lettering::Letters { family: Some(font.family.clone()), style, size: letters.size, colour: letters.colour }
}
