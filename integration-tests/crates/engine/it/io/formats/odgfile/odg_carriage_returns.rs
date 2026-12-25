//! **A carriage return in a shape's text does not stop a save into an `.odg` or a `.fodg`**. The text reaches the drawing the way a person gets it there: copied
//! in one window from a VSDX drawing whose words hold carriage returns, and pasted into an OpenDocument drawing in another. The file has a paragraph for each line, DiaCraft's data in it has the exact
//! words, after an edit of them too.

use diacraft_engine::{ClipboardOffer, Session};
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{save, shift};
use crate::io::formats::odgfile::odg_from_vsdx::last_breaks::{group, paragraphs};
use crate::io::formats::odgfile::odg_from_vsdx::{Trip, drawing, rect, text};
use crate::run;
use crate::support::native_common::{opened, pinned};
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, rect as flat_rect};

/// The rows of a run in an upright face and of one in a bold one.
const RUNS: &str = r#"<Section N="Character"><Row IX="0"><Cell N="Style" V="0"/></Row><Row IX="1"><Cell N="Style" V="1"/></Row></Section>"#;

/// The row of a field that shows the page's number.
const FIELD: &str = concat!(
    r#"<Section N="Field"><Row IX="0"><Cell N="Value" V="1" U="STR" F="PAGENUMBER()"/><Cell N="Format" V="esc(0)" U="STR" F="FIELDPICTURE(0)"/>"#,
    r#"<Cell N="Type" V="2"/></Row></Section>"#
);

/// A box of a VSDX drawing with the sections `rows` and the text element's content `words`.
fn boxed(rows: &str, words: &str) -> String {
    rect(1, 3.0, 5.0).replace("<Text>hello</Text>", &format!("{rows}<Text>{words}</Text>"))
}

/// The clipboard of a window that has copied the shape 1 of the VSDX drawing of `shapes`.
fn copied(shapes: &str) -> Vec<u8> {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "file.open", json!({ "path": dir.write("a.vsdx", &drawing(shapes)) }));
    run(&mut s, "edit.copy", json!({ "ids": [1] }));
    s.clipboard_fragment().unwrap().unwrap().fragment
}

/// A window with the OpenDocument drawing `name` (two boxes, `A` and `B`) open, and the copied shape `shapes` pasted into it.
fn pasted(dir: &Dir, name: &str, shapes: &str) -> Session {
    let held = Drawing::new().page(&[flat_rect("A", (2.0, 2.0, 4.0, 2.0), "first"), flat_rect("B", (10.0, 2.0, 4.0, 2.0), "second")].concat());
    let bytes = if name.ends_with(".fodg") { held.flat_bytes() } else { held.bytes() };
    let mut s = open_bytes_in(dir, name, &bytes);
    s.receive_clipboard(ClipboardOffer::Shapes(&copied(shapes))).unwrap();
    run(&mut s, "edit.paste", json!({}));
    s
}

/// The ID of the shape, at any depth of the first page, whose words begin with `first`.
fn shape_of(s: &Session, first: &str) -> u32 {
    let doc = s.document().unwrap();
    let mut stack: Vec<_> = doc.pages.get(0).unwrap().shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        if text(doc, shape.id).starts_with(first) {
            return shape.id;
        }
        stack.extend(shape.children.iter());
    }
    panic!("no shape of the page has words that begin with {first:?}");
}

/// The words of the shape, at any depth, whose words begin with `first`: the characters the model holds.
fn words(s: &Session, first: &str) -> String {
    text(s.document().unwrap(), shape_of(s, first))
}

/// The XML of the drawing: the content of a package, the whole of a flat file.
fn content(dir: &Dir, name: &str) -> String {
    let bytes = dir.read(name);
    if name.ends_with(".fodg") { String::from_utf8(bytes).unwrap() } else { content_of(&bytes) }
}

/// The paragraphs of the texts in the pages of the drawing, by the element that holds them.
fn lines(dir: &Dir, name: &str) -> Vec<Vec<String>> {
    let content = content(dir, name);
    paragraphs(&content[content.find("<draw:page").expect("the file has a page")..])
}

#[track_caller]
fn has_lines(dir: &Dir, name: &str, wanted: &[&str]) {
    let found = lines(dir, name);
    assert!(found.iter().any(|text| *text == wanted), "{name}: {wanted:?} is no text of {found:?}");
}

/// The element of the shape whose markup holds `word`, from its start tag to its end tag.
fn element(content: &str, word: &str) -> String {
    let at = content.find(word).unwrap_or_else(|| panic!("{word} is not in {content}"));
    let tags = ["<draw:custom-shape ", "<draw:polygon ", "<draw:path ", "<draw:rect "];
    let start = tags.iter().filter_map(|tag| content[..at].rfind(tag)).max().unwrap();
    let name = content[start + 1..].split(' ').next().unwrap();
    let close = format!("</{name}>");
    content[start..at + content[at..].find(&close).unwrap() + close.len()].to_owned()
}

/// `file.save` of a drawing nothing was done to since the last save: no edit, and the bytes of the file stay.
#[track_caller]
fn saves_again_as_no_edit(dir: &Dir, s: &mut Session, name: &str) {
    let before = dir.read(name);
    let said: Value = run(s, "file.save", json!({}));
    assert_eq!(said["edited"], false, "{name}: {said}");
    assert_eq!(dir.read(name), before, "{name}: the bytes");
}

/// The life of a pasted shape whose words hold a carriage return alone, one with a line feed after it, and a line feed that ends the text.
fn pasted_words_are_saved_read_back_and_edited(name: &str) {
    const HELD: &str = "one\rtwo\r\nthree\n";
    let dir = Dir::new();
    let mut s = pasted(&dir, name, &boxed("", "one&#xD;two&#xD;&#xA;three&#xA;"));
    assert_eq!(words(&s, "one"), HELD, "{name}: as it was pasted");
    assert_eq!(save(&mut s)["edited"], true, "{name}");
    has_lines(&dir, name, &["one", "two", "three"]);
    saves_again_as_no_edit(&dir, &mut s, name);
    let mut back = opened(&dir.path(name));
    assert_eq!(words(&back, "one"), HELD, "{name}: read back");
    saves_again_as_no_edit(&dir, &mut back, name);
    // Another shape is edited: the pasted one stays as the file has it, byte for byte.
    let kept = element(&content(&dir, name), ">three<");
    shift(&mut back, "A", 1.0, 0.0);
    assert_eq!(save(&mut back)["edited"], true, "{name}");
    assert_eq!(element(&content(&dir, name), ">three<"), kept, "{name}: the shape that was not touched");
    let mut back = opened(&dir.path(name));
    assert_eq!(words(&back, "one"), HELD, "{name}: after another shape was edited");
    // A word of the text itself is edited: the lines are written as before, and DiaCraft's data has the edited text with its carriage returns.
    let id = shape_of(&back, "one");
    run(&mut back, "shape.set_text", json!({ "id": id, "text": "TWO", "start": 4, "end": 7 }));
    assert_eq!(save(&mut back)["edited"], true, "{name}");
    has_lines(&dir, name, &["one", "TWO", "three"]);
    saves_again_as_no_edit(&dir, &mut back, name);
    assert_eq!(words(&opened(&dir.path(name)), "one"), "one\rTWO\r\nthree\n", "{name}: after its words were edited");
}

#[test]
fn a_pasted_shape_with_carriage_returns_is_saved_into_an_odg() {
    pasted_words_are_saved_read_back_and_edited("a.odg");
}

#[test]
fn a_pasted_shape_with_carriage_returns_is_saved_into_a_flat_drawing() {
    pasted_words_are_saved_read_back_and_edited("a.fodg");
}

/// A save, a second one with no edit, the file read again, and a word edited after that: the lines and the words of the shape whose words begin with `first`.
#[track_caller]
fn saved_read_and_edited(name: &str, shapes: &str, first: &str, texts: &[&[&str]], held: &[&str], edit: (usize, usize, usize, &str)) {
    let dir = Dir::new();
    let mut s = pasted(&dir, name, shapes);
    assert_eq!(save(&mut s)["edited"], true, "{name}");
    for lines in texts {
        has_lines(&dir, name, lines);
    }
    saves_again_as_no_edit(&dir, &mut s, name);
    let mut back = opened(&dir.path(name));
    for words_held in held {
        let start: String = words_held.chars().take_while(|c| !matches!(c, '\r' | '\n')).collect();
        assert_eq!(words(&back, &start), *words_held, "{name}: read back");
    }
    saves_again_as_no_edit(&dir, &mut back, name);
    let (at, from, to, with) = edit;
    let id = shape_of(&back, first);
    run(&mut back, "shape.set_text", json!({ "id": id, "text": with, "start": from, "end": to }));
    assert_eq!(save(&mut back)["edited"], true, "{name}");
    let mut edited: Vec<&str> = texts[at].to_vec();
    let line = edited.len() - 1;
    edited[line] = with;
    has_lines(&dir, name, &edited);
    saves_again_as_no_edit(&dir, &mut back, name);
}

/// A run of its own formatting that goes across a break, and a carriage return and its line feed that two runs divide: one end of a line.
#[test]
fn a_run_with_its_own_formatting_across_a_break() {
    let shapes = boxed(RUNS, "<cp IX='0'/>on<cp IX='1'/>e&#xD;tw<cp IX='0'/>o&#xD;<cp IX='1'/>&#xA;three");
    for name in ["a.odg", "a.fodg"] {
        saved_read_and_edited(name, &shapes, "one", &[&["one", "two", "three"]], &["one\rtwo\r\nthree"], (0, 9, 14, "THREE"));
    }
}

#[test]
fn a_field_beside_a_break() {
    let shapes = boxed(FIELD, "page <fld IX='0'>1</fld>&#xD;&#xA;two");
    for name in ["a.odg", "a.fodg"] {
        // `shape.set_text` counts the characters without those the field shows.
        saved_read_and_edited(name, &shapes, "page", &[&["page 1", "two"]], &["page 1\r\ntwo"], (0, 7, 10, "TWO"));
    }
}

/// A group's own words and its member's, each with a carriage return.
#[test]
fn the_words_of_a_group_and_of_its_member() {
    let shapes = group("<Text>one&#xD;two</Text>", "<Text>three&#xD;&#xA;four</Text>");
    saved_read_and_edited("a.odg", &shapes, "three", &[&["three", "four"], &["one", "two"]], &["one\rtwo", "three\r\nfour"], (0, 7, 11, "FOUR"));
}

/// A flat file keeps none of a group's own data, and this group has an outline of its own: a `.fodg` refuses it in the same words with carriage returns and with line feeds, so the data is the cause.
#[test]
fn a_flat_drawing_refuses_a_pasted_group_for_its_data_and_not_for_a_carriage_return() {
    let refusal = |shapes: &str| {
        let dir = Dir::new();
        let mut s = pasted(&dir, "a.fodg", shapes);
        let before = dir.read("a.fodg");
        let words = s.execute("file.save", &json!({})).unwrap_err().to_string();
        assert_eq!(dir.read("a.fodg"), before, "nothing was written");
        words
    };
    let with_returns = refusal(&group("<Text>one&#xD;two</Text>", "<Text>three&#xD;&#xA;four</Text>"));
    let with_feeds = refusal(&group("<Text>one&#xA;two</Text>", "<Text>three&#xA;four</Text>"));
    assert!(with_feeds.contains("has data of its own, and a flat file keeps none of it"), "{with_feeds}");
    assert_eq!(with_returns, with_feeds);
}

/// **V50 through both writers**: a new file (Save As) and a save into a file give the same paragraphs, and each is read back as it was.
#[test]
fn both_writers_give_the_same_paragraphs() {
    let cases: [(&str, &str, &[&str], &str); 3] = [
        ("", "one&#xD;two&#xA;three", &["one", "two", "three"], "one\rtwo\nthree"),
        ("", "a&#xD;&#xA;b", &["a", "b"], "a\r\nb"),
        (RUNS, "<cp IX='0'/>a&#xD;<cp IX='1'/>&#xA;b", &["a", "b"], "a\r\nb"),
    ];
    for (rows, markup, wanted, held) in cases {
        let shapes = boxed(rows, markup);
        let new = Trip::of(&drawing(&shapes));
        let content = content_of(&new.bytes());
        let found = paragraphs(&content[content.find("<draw:page").unwrap()..]);
        assert!(found.iter().any(|text| *text == wanted), "a new file of {markup}: {found:?}");
        assert_eq!(text(&new.after(), 1), held, "a new file of {markup}");
        for name in ["a.odg", "a.fodg"] {
            let dir = Dir::new();
            let mut s = pasted(&dir, name, &shapes);
            save(&mut s);
            has_lines(&dir, name, wanted);
            let start: String = held.chars().take_while(|c| !matches!(c, '\r' | '\n')).collect();
            assert_eq!(words(&opened(&dir.path(name)), &start), held, "{name} of {markup}");
        }
    }
}
