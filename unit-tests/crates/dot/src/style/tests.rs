use super::{Dash, Style, read};
use crate::notes::{Notes, class};

fn style(text: &str) -> (Style, Notes) {
    let mut notes = Notes::default();
    (read(text, &mut notes), notes)
}

#[test]
fn the_last_of_two_lines_holds_and_white_space_is_nothing() {
    assert_eq!(style("dotted, solid").0.dash, Dash::Solid);
    assert_eq!(style("solid,dashed").0.dash, Dash::Dashed);
    assert_eq!(style(" filled ,, rounded ").0, Style { filled: true, rounded: true, ..Style::default() });
    assert_eq!(style(""), (Style::default(), Notes::default()));
}

#[test]
fn an_item_that_is_not_drawn_is_counted_by_its_name() {
    let (read, notes) = style("rounded,filled,diagonals,tapered(1,2)");
    assert!(read.rounded && read.filled);
    assert_eq!(notes.get(class::STYLE_UNSUPPORTED).unwrap().cases, ["diagonals", "tapered"]);
    assert!(style("radial").0.filled);
}

#[test]
fn the_weight_is_bold_or_the_number_given() {
    assert_eq!(style("bold").0.weight, Some(2.0));
    assert_eq!(style("setlinewidth(3.5)").0.weight, Some(3.5));
    let (read, notes) = style("setlinewidth(x)");
    assert_eq!(read.weight, None);
    assert_eq!(notes.get(class::VALUE_INVALID).unwrap().count, 1);
    assert!(style("invis").0.hidden);
}
