use diacraft_engine::formatting::Align as HAlign;

use super::*;

fn para(direction: Direction) -> EditorParagraph {
    EditorParagraph { direction, align: HAlign::Left, ind_left: 0.0, ind_right: 0.0 }
}

#[test]
fn left_to_right_text_has_no_look() {
    let paragraphs = [para(Direction::LeftToRight)];
    assert_eq!(editor_look(&paragraphs, "plain text, 123 and \u{e9}\u{4e2d}"), None);
    assert_eq!(editor_look(&[], ""), None);
}

#[test]
fn a_paragraph_that_reads_right_to_left_or_a_letter_that_does_has_a_look() {
    let direction = |paragraphs: &[EditorParagraph], text| editor_look(paragraphs, text).map(|look| look.direction);
    assert_eq!(direction(&[para(Direction::RightToLeft)], "abc"), Some(TextDirection::RightToLeft));
    assert_eq!(
        direction(&[para(Direction::LeftToRight)], "abc \u{5d0}"),
        Some(TextDirection::LeftToRight),
        "the cell decides, and not the first strong letter"
    );
    assert_eq!(direction(&[], "\u{627}"), Some(TextDirection::LeftToRight));
    assert_eq!(direction(&[para(Direction::RightToLeft), para(Direction::LeftToRight)], "\u{5d0}\nabc"), Some(TextDirection::Auto));
}
