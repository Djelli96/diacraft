//! Two paragraphs of an `.odg` whose rows say the same by other words (one states the left, one states nothing) are each what they were after a trip through VSDX.

use super::{Dir, opened, said_by, saved_as};
use crate::support::odg_build::{Drawing, part_of};

/// A text box of the paragraphs `paragraphs`: `P1` states the left, `P2` a margin, and one with no style states nothing.
fn drawing(paragraphs: &[&str]) -> Vec<u8> {
    let mut d = Drawing::new().common(r#"<style:style style:name="standard" style:family="graphic"><style:text-properties fo:font-family="Liberation Sans" fo:font-size="18pt"/></style:style>"#);
    d.auto = concat!(
        r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties draw:fill="none" draw:stroke="none"/></style:style>"#,
        r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="start"/></style:style>"#,
        r#"<style:style style:name="P2" style:family="paragraph"><style:paragraph-properties fo:margin-left="0.6cm"/></style:style>"#
    )
    .to_owned();
    let paragraphs: String = paragraphs
        .iter()
        .enumerate()
        .map(|(at, style)| {
            let named = if style.is_empty() { String::new() } else { format!(r#" text:style-name="{style}""#) };
            format!("<text:p{named}>Alder {at}</text:p>")
        })
        .collect();
    d.page(&format!(
        r#"<draw:frame draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="12cm" svg:height="8cm"><draw:text-box>{paragraphs}</draw:text-box></draw:frame>"#
    ))
    .bytes()
}

/// The first row is left as it is and each later one is given the cells it lacks, so a style is told by the row its paragraph is on, and not by what the row says.
#[test]
fn paragraphs_on_rows_that_say_the_same_say_no_more_after_a_trip_through_vsdx() {
    for paragraphs in [&["P1", "", "P2"][..], &["P2", "P1", ""], &["P2", "", "P1", ""], &["", "P1", "P2", ""], &["P1", "", "P1", ""]] {
        let dir = Dir::new();
        let bytes = drawing(paragraphs);
        let direct = saved_as(&mut opened(&dir.write("src.odg", &bytes)), &dir, "direct.odg");
        saved_as(&mut opened(&dir.write("src2.odg", &bytes)), &dir, "mid.vsdx");
        let back = saved_as(&mut opened(&dir.path("mid.vsdx")), &dir, "back.odg");
        let said = |file: &[u8]| said_by(&part_of(file, "content.xml"));
        assert_eq!(said(&direct).len(), paragraphs.len());
        assert_eq!(said(&back), said(&direct), "{paragraphs:?}");
    }
}
