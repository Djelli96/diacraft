use diacraft_color::Rgba;
use diacraft_mermaid::notes::class;
use diacraft_mermaid::{Notes, Paint, Style};

use super::{Look, Looks, rgba};

#[test]
fn a_colour_is_read_as_css_has_it() {
    for (text, colour) in [
        ("#f9f", Rgba::rgb(255, 153, 255)),
        ("#333333", Rgba::rgb(51, 51, 51)),
        ("#11223380", Rgba::rgba(17, 34, 51, 128)),
        ("red", Rgba::rgb(255, 0, 0)),
        ("RebeccaPurple", Rgba::rgb(102, 51, 153)),
        ("rgb(1, 2, 3)", Rgba::rgb(1, 2, 3)),
        ("hsl(120, 100%, 50%)", Rgba::rgb(0, 255, 0)),
    ] {
        assert_eq!(rgba(text), Some(colour), "{text}");
    }
    for text in ["default", "inherit", "fillColor", "#ggg", "#12", "", "var(--x)", "red blue"] {
        assert_eq!(rgba(text), None, "{text}");
    }
}

/// A colour that is none is counted once, however many shapes have the style, and an earlier colour stays.
#[test]
fn a_colour_that_is_none_leaves_the_one_before_it() {
    let fill = |text: &str| Style { fill: Some(Paint::Colour(text.to_owned())), ..Style::default() };
    let mut notes = Notes::default();
    let looks = Looks::of(&[fill("red"), fill("nonsense")], &mut notes);
    assert_eq!(looks.together(&[0, 1]).fill, Some(Some(Rgba::rgb(255, 0, 0))));
    assert_eq!(looks.together(&[1]), Look::default());
    assert_eq!(looks.together(&[7]), Look::default(), "a place no style has");
    assert_eq!(notes.get(class::COLOUR_UNKNOWN).map(|noted| noted.count), Some(1));
}
