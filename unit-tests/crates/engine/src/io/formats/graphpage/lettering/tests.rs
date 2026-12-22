use super::{Align, Letters, Paragraph, Ruler, USUAL_LINE};

/// A label of empty lines takes work for each line and has no character. Each line counts as one, so labels of nothing else are not all laid out.
#[test]
fn an_empty_line_counts_toward_the_most_that_is_laid_out() {
    let lines = |count| vec![Paragraph { align: Align::Centre, text: "" }; count];
    let mut ruler = Ruler { left: 3, ..Ruler::new() };
    let taken_for = 4.0 * 12.0 / 72.0 * USUAL_LINE;
    assert!((ruler.size(&lines(4), &Letters::USUAL).1 - taken_for).abs() < 1.0e-12);
    assert_eq!(ruler.left, 3, "a label past it is not laid out");
    assert!(ruler.size(&lines(3), &Letters::USUAL).1 > 0.0);
    assert_eq!(ruler.left, 0);
}
