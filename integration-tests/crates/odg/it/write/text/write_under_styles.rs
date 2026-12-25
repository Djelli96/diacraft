//! What the styles under a run say, in a paragraph a save writes again: the runs keep the looks the model gives them, whatever the paragraph's style or the parent of their own states.

use diacraft_doc::TextPart;

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{open, open_bytes, part, real};
use crate::write::text::write_runs::{chars, row_cell, set_parts, set_row, shape, the_shape};

/// `P1` is centred and its text is slanted and of 20 points, `P2` is indented, `T1` is bold.
const STYLES: &str = r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/><style:text-properties fo:font-style="italic" fo:font-size="20pt"/></style:style><style:style style:name="P2" style:family="paragraph"><style:paragraph-properties fo:margin-left="0.5cm"/></style:style><style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#;

/// The common styles `Em`, `Strong` over it, and the paragraph style `Body`: slanted and spaced, bold, and of 20 points in capitals.
const COMMON: &str = r#"<style:style style:name="Em" style:family="text"><style:text-properties fo:font-style="italic" fo:letter-spacing="0.05cm"/></style:style><style:style style:name="Strong" style:family="text" style:parent-style-name="Em"><style:text-properties fo:font-weight="bold"/></style:style><style:style style:name="Body" style:family="paragraph"><style:text-properties fo:font-size="20pt" fo:text-transform="uppercase"/></style:style>"#;

/// For each run of characters of the text: the characters, the size of its row in points and the bits of its `Style`.
fn runs_of(doc: &diacraft_doc::Document) -> Vec<(String, Option<i64>, u32)> {
    let shape = the_shape(doc);
    let mut row = 0;
    let mut out = Vec::new();
    for part in shape.text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(c) => {
                let cell = |name: &str| row_cell(shape, "Character", row, name);
                out.push((c.to_string(), cell("Size").map(|s| (s * 72.0).round() as i64), cell("Style").unwrap_or(0.0) as u32));
            }
            _ => {}
        }
    }
    out
}

/// A paragraph made a list's leaves its style, which said the size and the slant of its text: the text keeps both, in a span of the file and beside it.
#[test]
fn a_paragraph_made_an_item_of_a_list_keeps_the_look_its_style_gave_its_text() {
    let inner = r#"<text:p text:style-name="P1"><text:span text:style-name="T1">ab</text:span>cd</text:p>"#;
    let mut o = open(&Drawing::a4().auto(STYLES).page(&shape("x", "1cm", inner)));
    assert_eq!(runs_of(&o.doc), [("ab".to_owned(), Some(20), 3), ("cd".to_owned(), Some(20), 2)]);
    set_row(&mut o, "Paragraph", 0, &[("HorzAlign", 1.0), ("Bullet", 1.0)]);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(row_cell(the_shape(&back.doc), "Paragraph", 0, "Bullet"), Some(1.0));
    assert_eq!(runs_of(&back.doc), runs_of(&o.doc), "{}", part(&saved.bytes, "content.xml"));
}

/// A paragraph put beside one whose style slants its text takes that style with its row, and its own text is upright where its row does not say it is slanted.
#[test]
fn a_paragraph_put_beside_one_of_a_slanted_style_has_the_look_of_its_own_row() {
    let mut o = open(&Drawing::a4().auto(STYLES).page(&shape("x", "1cm", r#"<text:p text:style-name="P1">ab</text:p>"#)));
    set_row(&mut o, "Character", 1, &[("Size", 0.125)]);
    set_parts(&mut o, vec![TextPart::Cp(0), TextPart::Pp(0), chars("ab\n"), TextPart::Cp(1), chars("cd")]);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(runs_of(&back.doc), [("ab\n".to_owned(), Some(20), 2), ("cd".to_owned(), Some(9), 0)], "{}", part(&saved.bytes, "content.xml"));
}

/// The span of a neighbour says less than its row does when the neighbour's style says the rest: a run of that row in a paragraph of another style is given all of it.
#[test]
fn a_run_of_a_neighbours_row_in_a_paragraph_of_another_style_has_the_whole_look() {
    let inner = r#"<text:p text:style-name="P1"><text:span text:style-name="T1">ab</text:span></text:p><text:p text:style-name="P2">ef</text:p>"#;
    let mut o = open(&Drawing::a4().auto(STYLES).page(&shape("x", "1cm", inner)));
    let bold =
        the_shape(&o.doc).text.iter().flat_map(|t| t.parts.iter()).find_map(|p| if let TextPart::Cp(ix) = p { Some(*ix) } else { None }).unwrap_or(0);
    let (first, second) = (row_cell(the_shape(&o.doc), "Paragraph", 0, "HorzAlign"), row_cell(the_shape(&o.doc), "Paragraph", 1, "IndLeft"));
    assert!(first.is_some() && second.is_some(), "a row for each paragraph");
    let plain = 1 - bold;
    let parts = vec![TextPart::Cp(bold), TextPart::Pp(0), chars("ab\n"), TextPart::Pp(1), chars("cd\n"), TextPart::Cp(plain), chars("ef")];
    set_parts(&mut o, parts);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let back = open_bytes(saved.bytes.clone());
    let looks: Vec<(String, Option<i64>, u32)> = runs_of(&back.doc);
    let joined: String = looks.iter().filter(|(_, size, bits)| *size == Some(20) && *bits == 3).map(|(c, ..)| c.as_str()).collect();
    assert_eq!(joined.trim_end(), "ab\ncd", "{looks:?}\n{}", part(&saved.bytes, "content.xml"));
}

/// A run whose row says nothing of what a common style under it states has its own look, whether that style is the paragraph's, the parent of the run's or a parent of that one. Its style says the
/// attributes those state and no other.
#[test]
fn a_run_over_common_styles_says_what_they_state_and_its_row_does_not() {
    let auto = r##"<style:style style:name="T1" style:family="text" style:parent-style-name="Strong"><style:text-properties fo:color="#cc0000"/></style:style>"##;
    let stated = |content: &str, name: &str| content.split("</office:automatic-styles>").next().is_some_and(|styles| styles.contains(name));
    let cases = [
        (
            r#"<text:p>ab<text:span text:style-name="T1">cd</text:span></text:p>"#,
            ["fo:font-style=\"normal\"", "fo:letter-spacing=\"normal\""],
            ["fo:text-transform", "style:text-scale"],
        ),
        (
            r#"<text:p text:style-name="Body">cd</text:p>"#,
            ["fo:text-transform=\"none\"", "fo:font-size=\"9pt\""],
            ["fo:letter-spacing", "style:text-scale"],
        ),
    ];
    for (inner, says, leaves) in cases {
        let mut o = open(&Drawing::a4().common(COMMON).auto(auto).page(&shape("x", "1cm", inner)));
        let row = the_shape(&o.doc).text.iter().flat_map(|t| t.parts.iter()).fold(0, |row, p| if let TextPart::Cp(ix) = p { *ix } else { row });
        set_row(&mut o, "Character", row, &[("Size", 0.125)]);
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
        let content = part(&saved.bytes, "content.xml");
        assert!(says.iter().all(|name| stated(&content, name)), "{says:?}: {content}");
        assert!(leaves.iter().all(|name| !stated(&content, name)), "{leaves:?}: {content}");
        let back = open_bytes(saved.bytes.clone());
        assert_eq!(runs_of(&back.doc).last(), Some(&("cd".to_owned(), Some(9), 0)), "{content}");
    }
}

/// A run put on another row, which says less than the row the file has it on, shows what that row says and what the shape gives: its style, made from the one its span names, says no to what that
/// style's parent states.
#[test]
fn a_run_put_on_a_row_that_says_less_has_nothing_of_its_old_look() {
    let auto =
        r#"<style:style style:name="T1" style:family="text" style:parent-style-name="Em"><style:text-properties fo:font-size="9pt"/></style:style>"#;
    let mut o =
        open(&Drawing::a4().common(COMMON).auto(auto).page(&shape("x", "1cm", r#"<text:p><text:span text:style-name="T1">cd</text:span></text:p>"#)));
    assert_eq!(runs_of(&o.doc), [("cd".to_owned(), Some(9), 2)]);
    set_row(&mut o, "Character", 1, &[("Size", 0.125)]);
    set_parts(&mut o, vec![TextPart::Cp(1), chars("cd")]);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(runs_of(&back.doc), [("cd".to_owned(), Some(9), 0)], "{}", part(&saved.bytes, "content.xml"));
}
