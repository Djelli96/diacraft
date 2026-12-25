//! **What other programs show of the words of a shape**: the value that a cell of a run has from the theme is in the markup in every shape, and a save that writes a format no `.odg` says names it.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_save_after_save::normal_shape;
use crate::io::formats::odgfile::odg_theme_look::{of_another_vsdx, save_as, shapes, shown, with_the_look};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, content_of};

/// The words of the warning.
const PLAIN: &str = "a format that an .odg cannot say";

/// How many of the warnings of `said` name words that other programs show otherwise.
fn warned(said: &Value) -> usize {
    said["warnings"].as_array().map_or(0, |words| words.iter().filter_map(Value::as_str).filter(|words| words.contains(PLAIN)).count())
}

/// Saves the drawing into its file (`as_new` is none) or as the file `as_new`, asserts that nothing is lost, and gives the answer.
fn save(s: &mut Session, dir: &Dir, as_new: Option<&str>) -> Value {
    let Some(name) = as_new else {
        let said = run(s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{said}");
        with_the_look(&said);
        return said;
    };
    save_as(s, dir, name)
}

/// **A part of a text formatted alone keeps the theme's color in the markup, in a shape that follows the theme by a style of its own** (`Normal`, based on `Theme`): the row of the rest holds the word for the
/// theme's value, which the markup says as what it shows. The word comes back, after a format, an undo and another theme too. (The markup said no color, and other programs showed the words black.)
#[test]
fn the_color_of_the_theme_is_on_the_words_of_a_shape_of_a_style_based_on_the_theme() {
    for as_new in [false, true] {
        let dir = Dir::new();
        let mut s = normal_shape(&dir, "");
        run(&mut s, "shape.set_text", json!({ "page": 1, "id": 1, "text": "Hello words" }));
        run(&mut s, "text.format", json!({ "ids": [1], "start": 0, "end": 5, "underline": true }));
        save_as(&mut s, &dir, "0.odg");
        let mut s = opened(&dir.path("0.odg"));
        let words = |s: &Session| {
            let shape = shapes(s.document().unwrap())[0].clone();
            let rows = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Character");
            rows.flat_map(|section| section.rows.iter().map(|row| row.cells.get("Color").cloned()).collect::<Vec<_>>()).collect::<Vec<_>>()
        };
        for (at, (command, params)) in [
            ("text.format", json!({ "ids": [1], "start": 6, "end": 11, "bold": true })),
            ("edit.undo", json!({})),
            ("theme.apply", json!({ "theme": "cinderglow", "variant": 2 })),
        ]
        .into_iter()
        .enumerate()
        {
            let what = format!("{command}, each save a new file: {as_new}");
            run(&mut s, command, params);
            let name = if as_new { format!("{}.odg", at + 1) } else { "0.odg".to_owned() };
            let said = save(&mut s, &dir, as_new.then_some(name.as_str()));
            assert_eq!(warned(&said), 0, "{what}: other programs show the words as they are: {said}");
            let color = shown(&mut s)[0]["color"].as_str().unwrap().to_owned();
            assert!(content_of(&dir.read(&name)).contains(&format!("fo:color=\"{color}\"")), "{what}: {color}");
            let mut back = opened(&dir.path(&name));
            assert_eq!(shown(&mut back)[0]["color"], color, "{what}");
            assert_eq!(words(&back), words(&s), "{what}: the word for the theme's value comes back");
        }
    }
}

/// **A save that writes words with a format that no `.odg` says names it**, once for the drawing, in a new file and in the file itself: the transparency of a color. DiaCraft reads it back with the same value, and
/// other programs show the words without it. A transparency of 0 shows as it is, and a save that writes no words names nothing.
#[test]
fn a_format_that_no_odg_says_is_named_by_the_save_that_writes_it() {
    for (transparency, named) in [("0.25", 1), ("0", 0)] {
        let rows = format!("<Section N=\"Character\"><Row IX=\"0\"><Cell N=\"ColorTrans\" V=\"{transparency}\"/></Row></Section>");
        let text = format!("{rows}<Text><cp IX=\"0\"/>Hello</Text>");
        let dir = Dir::new();
        let mut s = of_another_vsdx(&dir, &[("<Text>Hello</Text>", &text)]);
        assert_eq!(warned(&save_as(&mut s, &dir, "0.odg")), named, "{transparency}: a new file");
        let mut s = opened(&dir.path("0.odg"));
        let held = |s: &Session| {
            let shape = shapes(s.document().unwrap())[0].clone();
            let rows = shape.sheet.sections.iter().flat_map(|section| section.rows.iter().cloned().collect::<Vec<_>>());
            rows.filter_map(|row| row.cells.get("ColorTrans").and_then(|cell| cell.value.clone())).collect::<Vec<_>>()
        };
        let was = held(&s);
        assert_eq!(was.len(), 1, "{transparency}: DiaCraft reads it back");
        for as_new in [None, Some("1.odg")] {
            run(&mut s, "text.format", json!({ "ids": [1], "italic": as_new.is_none() }));
            assert_eq!(warned(&save(&mut s, &dir, as_new)), named, "{transparency}, {as_new:?}: the words are written");
            assert_eq!(held(&opened(&dir.path(as_new.unwrap_or("0.odg")))), was, "{transparency}, {as_new:?}: and read back");
        }
        run(&mut s, "shape.format", json!({ "ids": [1], "line": "#ff0000" }));
        assert_eq!(warned(&save(&mut s, &dir, None)), 0, "{transparency}: no words are written");
    }
}
