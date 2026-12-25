//! What another program draws of a saved file: the markup of a shape says what the drawing shows, and the cells that made it ride in DiaCraft's data.

mod drawing_scale;
mod gradients;
mod page_one;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_testkit::package::VsdxBuilder;
use serde_json::json;

use super::super::{Trip, cells, drawing, lines, page, root_style, shape, value};
use super::pictures::{picture, pictured};
use crate::run;
use crate::support::odg_build::content_of;

/// A shape of the size `w` by `h` in the middle of the page, with the content `inner` after its frame.
fn sized(id: u32, (w, h): (f64, f64), inner: &str) -> String {
    let frame =
        cells(&[("PinX", 4.0, ""), ("PinY", 5.0, ""), ("Width", w, ""), ("Height", h, ""), ("LocPinX", w / 2.0, ""), ("LocPinY", h / 2.0, "")]);
    shape(id, r#"Type="Shape""#, &format!("{frame}{inner}"))
}

/// The section of `points` with the cell `flag` of it at 1.
fn flagged(flag: &str, points: &[(f64, f64)]) -> String {
    lines(points).replace(r#"IX="0">"#, &format!(r#"IX="0"><Cell N="{flag}" V="1"/>"#))
}

/// The paths of the file's shapes, in order.
fn paths(trip: &Trip) -> Vec<String> {
    content_of(&trip.bytes()).split("draw:enhanced-path=\"").skip(1).map(|rest| rest.split('"').next().unwrap().to_owned()).collect()
}

/// The notes of the save that say an outline is a rectangle.
fn rectangles(trip: &Trip) -> usize {
    trip.said["warnings"].as_array().map_or(0, |all| all.iter().filter(|w| w.as_str().unwrap().contains("written as a rectangle")).count())
}

/// **An outline of plain numbers is written as the outline it is**: an open line without a fill, which another program fills with its default color when it is a box in the file.
#[test]
fn an_open_line_of_plain_numbers_is_written_as_the_line_and_not_as_a_box() {
    let trip = Trip::of(&drawing(&sized(1, (4.0, 2.0), &flagged("NoFill", &[(0.5, 0.5), (2.0, 1.5), (3.5, 0.5)]))));
    assert_eq!(paths(&trip), ["M 2700 16200 L 10800 5400 18900 16200 F N"]);
    assert_eq!(rectangles(&trip), 0, "{}", trip.said);
    trip.same();
}

/// The same of a closed outline, of one with no line, of a line with no height and of a length beside the size.
#[test]
fn an_outline_of_plain_numbers_and_lengths_is_written_by_its_values() {
    let around = [(0.0, 0.0), (3.0, 0.0), (4.0, 1.0), (3.0, 2.0), (0.0, 2.0), (0.0, 0.0)];
    let beside = lines(&[(0.0, 0.0), (3.5, 1.0)]).replace(r#"N="X" V="3.5""#, r#"N="X" V="3.5" F="Width-0.5""#);
    for (size, inner, path) in [
        ((4.0, 2.0), lines(&around), "M 0 21600 L 16200 21600 21600 10800 16200 0 0 0 0 21600 Z N"),
        ((4.0, 2.0), flagged("NoLine", &around), "M 0 21600 L 16200 21600 21600 10800 16200 0 0 0 0 21600 Z S N"),
        ((4.0, 0.0), flagged("NoFill", &[(0.0, 0.0), (3.0, 0.0)]), "M 0 21600 L 16200 21600 F N"),
        ((4.0, 2.0), beside, "M 0 21600 L 18900 10800 N"),
    ] {
        let trip = Trip::of(&drawing(&sized(1, size, &inner)));
        assert_eq!(paths(&trip), [path], "{inner}");
        assert_eq!(rectangles(&trip), 0, "{path}: {}", trip.said);
        trip.same();
    }
}

/// **A rectangle that stands for an outline says what the outline fills and strokes**: a spline of missing cells, which no path says, that is a line only, a fill only and neither.
#[test]
fn a_rectangle_that_stands_for_an_outline_is_filled_and_stroked_as_the_outline_is() {
    let spline = |flags: &str| {
        format!(
            r#"<Section N="Geometry" IX="0">{flags}<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="NURBSTo" IX="2"><Cell N="X" V="4"/><Cell N="Y" V="2"/></Row></Section>"#
        )
    };
    let flag = |name: &str| format!(r#"<Cell N="{name}" V="1"/>"#);
    for (flags, ending) in [
        (String::new(), "Z N"),
        (flag("NoFill"), "Z F N"),
        (flag("NoLine"), "Z S N"),
        (flag("NoShow"), "Z F S N"),
        (flag("NoFill") + &flag("NoLine"), "Z F S N"),
    ] {
        let trip = Trip::of(&drawing(&sized(1, (4.0, 2.0), &spline(&flags))));
        assert_eq!(paths(&trip), [format!("M 0 0 L 21600 0 21600 21600 0 21600 {ending}")], "{flags}");
        assert_eq!(rectangles(&trip), 1, "{flags}: {}", trip.said);
        trip.same();
    }
}

/// **A flat shape has no extrusion**, whatever cells of a 3-D turn or a bevel it holds or takes from its style: LibreOffice lights such a body and draws no line on it. One of a depth or a turn
/// has.
#[test]
fn a_shape_whose_solid_has_no_depth_and_no_turn_is_written_flat() {
    let square = lines(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0), (0.0, 0.0)]);
    let extruded = |trip: &Trip| content_of(&trip.bytes()).contains("draw:extrusion=\"true\"");
    let of = |more: &[(&str, f64, &str)]| drawing(&sized(1, (2.0, 2.0), &format!("{}{square}", cells(more))));
    for flat in [
        &[("RotationType", 7.0, ""), ("BevelMaterialType", 15.0, ""), ("BevelLightingType", 27.0, "")][..],
        &[("RotationType", 1.0, ""), ("RotationXAngle", 0.0, ""), ("RotationYAngle", 0.0, "")],
        &[("RotationType", 4.0, "")],
        &[("BevelTopType", 5.0, ""), ("BevelDepthColor", 1.0, "")],
    ] {
        let trip = Trip::of(&of(flat));
        assert!(!extruded(&trip), "{flat:?}: {}", content_of(&trip.bytes()));
        trip.same();
        // A turn given later is written, and comes back. A shape of no kind of turn has none, whatever its angles are.
        if flat.iter().all(|(name, ..)| *name != "RotationType") {
            continue;
        }
        let mut s = trip.open();
        run(&mut s, "shape.rotation_3d", json!({ "ids": [1], "x": 30 }));
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{flat:?}: {said}");
        assert!(extruded(&trip) && value(&trip.after(), 1, "RotationXAngle") > 0.5, "{flat:?}");
    }
    for solid in [
        &[("RotationType", 7.0, ""), ("BevelDepthSize", 0.05, "")][..],
        &[("RotationType", 1.0, ""), ("RotationXAngle", 0.5, "")],
        &[("BevelTopType", 5.0, ""), ("BevelTopHeight", 0.05, "")],
    ] {
        let trip = Trip::of(&of(solid));
        assert!(extruded(&trip), "{solid:?}: {}", content_of(&trip.bytes()));
        trip.same();
    }
    // The cells of a style.
    let style = root_style(&cells(&[("RotationType", 7.0, ""), ("BevelMaterialType", 15.0, "")]));
    let trip = Trip::of(&VsdxBuilder::new().styles(&style).page(page("", &sized(1, (2.0, 2.0), &square))).build());
    assert!(!extruded(&trip), "{}", content_of(&trip.bytes()));
    trip.same();
}

/// What the first style of the file says of the attribute `name`.
fn said_of(trip: &Trip, name: &str) -> Option<String> {
    let content = content_of(&trip.bytes());
    Some(content.split_once(&format!(" {name}=\""))?.1.split('"').next()?.to_owned())
}

/// **A picture has the border and the ground that its outline shows**, and none without an outline: its line pattern alone, which most pictures take from their style, draws none in DiaCraft.
#[test]
fn a_picture_whose_outline_is_not_stroked_is_written_with_no_border() {
    let around = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    let own = cells(&[("LinePattern", 1.0, ""), ("FillPattern", 1.0, "")]);
    let none = own.replace(r#"V="1""#, r#"V="0""#);
    let both = flagged("NoLine", &around).replace(r#"N="NoLine" V="1"/>"#, r#"N="NoLine" V="1"/><Cell N="NoFill" V="1"/>"#);
    for (more, outline, fill, stroke) in [
        ("", String::new(), "none", "none"),
        (&own, String::new(), "none", "none"),
        (&none, lines(&around), "none", "none"),
        ("", both, "none", "none"),
        (&own, flagged("NoShow", &around), "none", "none"),
        ("", flagged("NoLine", &around), "solid", "none"),
        (&own, flagged("NoFill", &around), "none", "solid"),
        ("", lines(&around), "solid", "solid"),
    ] {
        let trip = Trip::of(&pictured("png", &picture("png", more, &outline)));
        let said = [said_of(&trip, "draw:fill"), said_of(&trip, "draw:stroke")];
        assert_eq!(said, [Some(fill.to_owned()), Some(stroke.to_owned())], "{more} {outline}");
        trip.same();
        // The pattern the picture shows once its outline is stroked is still the one it had.
        assert_eq!(pattern(&trip.after(), "LinePattern"), pattern(&trip.before, "LinePattern"), "{more} {outline}");
        assert_eq!(pattern(&trip.after(), "FillPattern"), pattern(&trip.before, "FillPattern"), "{more} {outline}");
    }
}

/// The number the picture shows for the pattern cell `name`.
fn pattern(doc: &Document, name: &str) -> Option<f64> {
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(doc.pages.iter().next()?.id), 0));
    Resolver::new(doc).resolve_or_root(&at, &CellAddr::direct(name))?.value.cell?.value.as_ref()?.number()
}
