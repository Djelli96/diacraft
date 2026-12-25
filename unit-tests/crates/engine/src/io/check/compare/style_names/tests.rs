//! The name of an automatic paragraph style is no content of a shape, and what the style says is.

use diacraft_doc::Document;

use crate::io::check::Class;

/// A paragraph style of the name, with what no cell reads of it: an opacity.
fn style(name: &str, opacity: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="paragraph"><loext:graphic-properties draw:opacity="{opacity}"/></style:style>"#)
}

/// The flat drawing of a rectangle whose text has the paragraph style `named`, with the common styles `common` and the automatic ones `automatic`; the rectangle is on the master page when
/// `behind`.
fn drawing(named: &str, common: &str, automatic: &str, behind: bool) -> Document {
    let shape = format!(
        r#"<draw:rect draw:text-style-name="{named}" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="1cm" svg:y="2cm"><text:p>AA</text:p></draw:rect>"#
    );
    let (master, page) = if behind { (shape.as_str(), "") } else { ("", shape.as_str()) };
    let text = format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?>"#,
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
            r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" office:version="1.3" "#,
            r#"office:mimetype="application/vnd.oasis.opendocument.graphics"><office:styles>{common}</office:styles><office:automatic-styles>"#,
            r#"<style:page-layout style:name="PM0"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm"/></style:page-layout>{automatic}"#,
            r#"</office:automatic-styles><office:master-styles><style:master-page style:name="Default" style:page-layout-name="PM0">{master}</style:master-page>"#,
            r#"</office:master-styles><office:body><office:drawing><draw:page draw:name="page1" draw:master-page-name="Default">{page}</draw:page>"#,
            r#"</office:drawing></office:body></office:document>"#
        ),
        common = common,
        automatic = automatic,
        master = master,
        page = page
    );
    diacraft_odg::read(text.as_bytes(), &diacraft_odg::Limits::default()).expect("the drawing is read").0
}

/// What the check counts as kept data that did not come back when the drawing `before` is in the file as `after`, by the way of the model writer or not.
fn lost(before: &Document, after: &Document, by_the_model: bool) -> u64 {
    let budget = super::super::budget(before, after);
    let mut walk = super::super::Compare::new(before, after, false, budget);
    if by_the_model {
        walk = walk.for_odg_model();
    }
    assert_eq!(walk.run(), Ok(()));
    walk.tally.count(Class::KeptData)
}

#[test]
fn an_automatic_style_of_another_name_that_says_the_same_is_the_same() {
    for behind in [false, true] {
        let was = drawing("P1", "", &style("P1", "50%"), behind);
        assert_eq!(lost(&was, &was, true), 0);
        // The old name stands for another style in the file, as where two shapes that shared a style need two.
        let now = drawing("P3", "", &format!("{}{}", style("P1", "20%"), style("P3", "50%")), behind);
        assert_eq!(lost(&was, &now, true), 0, "on a master page: {behind}");
        assert_eq!(lost(&was, &now, false), 1, "a file that no writer of styles made keeps the name");
    }
}

/// A flat file declares a namespace at its root, and the writer on the element that needs it.
#[test]
fn a_namespace_that_the_element_declares_itself_is_no_difference() {
    let declares = |style: &str| {
        let own = "<loext:graphic-properties xmlns:loext=\"urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0\" ";
        style.replace("<loext:graphic-properties ", own)
    };
    let was = drawing("P1", "", &style("P1", "50%"), false);
    let now = drawing("P3", "", &declares(&style("P3", "50%")), false);
    assert_eq!((lost(&was, &now, true), lost(&now, &was, true)), (0, 0));
    let other = drawing("P3", "", &declares(&style("P3", "20%")), false);
    assert_eq!((lost(&was, &other, true), lost(&other, &was, true)), (1, 1));
    // An element inside the one that the style holds is looked at too.
    let inside = |name: &str, says: &str| {
        let tabs = format!("<loext:tab loext:position=\"{says}\"/>");
        style(name, "50%").replace("draw:opacity=\"50%\"/>", &format!("draw:opacity=\"50%\">{tabs}</loext:graphic-properties>"))
    };
    let was = drawing("P1", "", &inside("P1", "1cm"), false);
    assert_eq!(lost(&was, &drawing("P3", "", &declares(&inside("P3", "1cm")), false), true), 0);
    assert_eq!(lost(&was, &drawing("P3", "", &declares(&inside("P3", "2cm")), false), true), 1);
    assert_eq!(lost(&was, &drawing("P3", "", &declares(&style("P3", "50%")), false), true), 1);
}

#[test]
fn an_automatic_style_that_says_something_else_is_a_loss() {
    for behind in [false, true] {
        let was = drawing("P1", "", &style("P1", "50%"), behind);
        let other = drawing("P3", "", &style("P3", "20%"), behind);
        assert_eq!(lost(&was, &other, true), 1, "on a master page: {behind}");
        let nothing = drawing("P3", "", r#"<style:style style:name="P3" style:family="paragraph"/>"#, behind);
        assert_eq!(lost(&was, &nothing, true), 1, "on a master page: {behind}");
        // What the file says more is no loss.
        assert_eq!(lost(&nothing, &was, true), 0, "on a master page: {behind}");
    }
}

#[test]
fn the_name_of_a_common_style_is_asked_for() {
    let common = format!("{}{}", style("Wall", "50%"), style("Door", "50%"));
    let was = drawing("Wall", &common, "", false);
    assert_eq!(lost(&was, &was, true), 0);
    assert!(lost(&was, &drawing("Door", &common, "", false), true) > 0, "another common style");
    assert!(lost(&was, &drawing("P3", &common, &style("P3", "50%"), false), true) > 0, "an automatic one in place of a common one");
    assert!(lost(&drawing("P3", &common, &style("P3", "50%"), false), &was, true) > 0, "a common one in place of an automatic one");
}
