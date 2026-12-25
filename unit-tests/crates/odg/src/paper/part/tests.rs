use super::super::scale::{Scale, Way};
use super::*;

/// The declarations of a part, as LibreOffice binds them.
const NAMES: &str = concat!(
    r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
    r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
    r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0""#
);

/// The part of 1 to 10 with its lengths changed `way`.
fn changed(part: &str, way: Way) -> Option<String> {
    let change = Change { scale: Scale::of(1.0, 10.0).unwrap(), way };
    let made = rescaled("content.xml", part.as_bytes(), change, &Limits::default(), &mut Work::default()).unwrap();
    made.map(|made| String::from_utf8(made).unwrap())
}

/// `paper` with `{…}` round each length on paper is that part, and with each ten times as long the drawing's: either becomes the other.
#[track_caller]
fn both(marked: &str) {
    let root = |text: &str| format!("<office:document-content {NAMES}>{text}</office:document-content>");
    let paper = root(&marked.replace(['{', '}'], ""));
    let mut drawing = String::new();
    for (at, piece) in marked.split(['{', '}']).enumerate() {
        if at % 2 == 0 {
            drawing.push_str(piece);
        } else {
            let end = piece.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(piece.len());
            let (number, unit) = piece.split_at(end);
            drawing.push_str(&format!("{}{unit}", (number.parse::<f64>().unwrap() * 100.0).round() / 10.0));
        }
    }
    let drawing = root(&drawing);
    assert_eq!(changed(&paper, Way::ToDrawing).as_deref(), Some(drawing.as_str()));
    assert_eq!(changed(&drawing, Way::ToPaper).as_deref(), Some(paper.as_str()));
}

#[test]
fn the_place_and_the_size_of_each_shape_of_a_page_are_changed() {
    both(concat!(
        r#"<draw:page draw:name="a"><draw:rect svg:x="{1cm}" svg:y="{2cm}" svg:width="{3.5cm}" svg:height="{4cm}" draw:corner-radius="{0.2cm}" draw:z-index="1"/>"#,
        r#"<draw:g svg:y="{2cm}"><draw:line svg:x1="{1in}" svg:y1="0in" svg:x2="{2in}" svg:y2="{3in}"/></draw:g>"#,
        r#"<draw:circle svg:cx="{1cm}" svg:cy="{1cm}" svg:r="{0.5cm}"/><draw:ellipse svg:cx="{1cm}" svg:cy="{1cm}" svg:rx="{0.5cm}" svg:ry="{0.6cm}"/>"#,
        r#"<draw:custom-shape draw:transform="rotate (0.5) translate ({1cm} {2cm})" svg:width="{1cm}" svg:height="{1cm}">"#,
        r#"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0" draw:extrusion-viewpoint="({3.5cm} {-3.5cm} {25cm})" draw:extrusion-depth="36pt 0"/></draw:custom-shape>"#,
        r#"<draw:caption draw:caption-point-x="{-1cm}" draw:caption-point-y="{1.5cm}" svg:x="{1cm}"/></draw:page>"#
    ));
}

#[test]
fn a_connectors_path_is_on_the_page_and_the_path_of_a_shape_in_its_box() {
    both(concat!(
        r#"<draw:page><draw:connector svg:x1="{1cm}" svg:d="M{100} {200}L{300} {400}" svg:viewBox="0 0 {201} {202}" draw:line-skew="0cm {1cm}"/>"#,
        r#"<draw:path svg:d="M100 200L300 400" svg:viewBox="0 0 201 202" svg:width="{2cm}"/><draw:polygon draw:points="0,0 10,10" svg:viewBox="0 0 10 10"/></draw:page>"#
    ));
}

#[test]
fn a_glue_point_told_from_an_edge_is_changed_and_one_told_in_shares_stays() {
    both(
        r#"<draw:page><draw:rect svg:x="{1cm}"><draw:glue-point svg:x="{1cm}" svg:y="{1cm}" draw:align="top-left"/><draw:glue-point svg:x="5cm" svg:y="5cm"/></draw:rect></draw:page>"#,
    );
}

#[test]
fn the_size_of_a_page_is_changed_and_its_margins_stay() {
    both(concat!(
        r#"<style:page-layout style:name="P1"><style:page-layout-properties fo:page-width="{21cm}" fo:page-height="{29.7cm}" fo:margin-top="1cm"/></style:page-layout>"#,
        r#"<style:page-layout style:name="P0"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm"/></style:page-layout>"#,
        r#"<style:master-page style:name="M" style:page-layout-name="P1"><draw:rect svg:x="{1cm}"/><presentation:notes style:page-layout-name="P0"><draw:rect svg:x="1cm"/></presentation:notes>"#,
        r#"<draw:rect svg:x="{1cm}"/></style:master-page>"#
    ));
}

#[test]
fn what_is_outside_of_a_page_stays() {
    for text in [
        r#"<style:style><style:graphic-properties svg:stroke-width="1cm" fo:padding-left="1cm" draw:shadow-offset-x="1cm"/></style:style><draw:page/>"#,
        r#"<draw:marker svg:viewBox="0 0 20 30" svg:d="M10 0L0 30"/>"#,
        r#"<draw:page><draw:object><office:document><draw:page><draw:rect svg:x="1cm"/></draw:page></office:document></draw:object></draw:page>"#,
        r#"<draw:page><draw:rect svg:x="50%" draw:style-name="1cm" x="1cm"/></draw:page>"#,
    ] {
        let part = format!("<office:document-content {NAMES}>{text}</office:document-content>");
        assert_eq!((changed(&part, Way::ToDrawing), changed(&part, Way::ToPaper)), (None, None), "{text}");
    }
}

#[test]
fn a_part_that_is_not_well_formed_is_refused() {
    let change = Change { scale: Scale::of(1.0, 10.0).unwrap(), way: Way::ToDrawing };
    let refused = rescaled("content.xml", b"<a><b></a>", change, &Limits::default(), &mut Work::default());
    assert!(matches!(refused, Err(OdgError::Xml { part, .. }) if part == "content.xml"));
}

/// A few letters may stand for a number of many digits: the part made is no longer than a part may be.
#[test]
fn a_part_that_grows_past_what_a_part_may_be_is_refused() {
    let part = format!(r#"<office:document-content {NAMES}><draw:page><draw:rect svg:x="1e28cm"/></draw:page></office:document-content>"#);
    let change = Change { scale: Scale::of(1.0, 10.0).unwrap(), way: Way::ToDrawing };
    let within = |more: usize| {
        let container = diacraft_container::Limits { max_part_bytes: (part.len() + more) as u64, ..Limits::default().container };
        rescaled("content.xml", part.as_bytes(), change, &Limits { container, ..Limits::default() }, &mut Work::default())
    };
    let made = within(26).unwrap().unwrap();
    assert_eq!(made.len(), part.len() + 26, "thirty digits in place of four letters");
    assert!(matches!(within(25), Err(OdgError::Container(diacraft_container::ContainerError::PartTooLarge { .. }))));
}
