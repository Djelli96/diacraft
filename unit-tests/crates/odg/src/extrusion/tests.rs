use diacraft_doc::{Cell, CellName, Value};

use super::*;

fn sheet(cells: &[(&str, &str)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    sheet
}

fn value<'a>(e: &'a Extrusion, local: &str) -> Option<&'a str> {
    e.attrs.iter().find(|((_, l), _)| *l == local).map(|(_, v)| v.as_str())
}

#[test]
fn a_plain_decimal_has_no_exponent_no_trailing_zero_and_no_negative_zero() {
    assert_eq!(decimal(18.000_000_000_1, 4), "18");
    assert_eq!(decimal(-0.000_000_1, 4), "0");
    assert_eq!(decimal(-0.5, 6), "-0.5");
    assert_eq!(decimal(1.732_050_807_568_877, 6), "1.732051");
    assert_eq!(decimal(f64::NAN, 4), "0");
    assert_eq!(decimal(MOST, 4), "1000000");
}

/// A word of a few characters may be a number of 309 digits: it is counted in its short form, so that a value of many of them costs about what it is long.
#[test]
fn a_number_far_past_any_drawing_is_counted_in_a_few_characters() {
    for word in ["1e308", "-1e308", "1e308%", "9e99"] {
        let counted = canonical(&format!("{word} ").repeat(1_000));
        assert!(counted.len() <= 8_000, "{word}: {} bytes for 1,000 words", counted.len());
    }
    assert!(canonical(&format!("1{}cm", "0".repeat(300))).len() <= 30, "a length of 301 digits");
    assert!(decimal(f64::MIN, 6).len() <= 24);
    // The numbers of a drawing are counted as they were.
    assert_eq!(canonical("(50000 0 1000000.5) 45% 2cm"), "50000 0 1000000.5 45% 2000hmm");
    assert_eq!(decimal(999_999_999_999_999.0, 2), "999999999999999");
}

/// The x and y of a viewpoint the file holds stay; any other form of text is left for the provisional ones.
#[test]
fn a_viewpoint_keeps_the_x_and_y_of_the_file() {
    assert_eq!(viewpoint(2.0, None), "(0in 0in 2in)");
    assert_eq!(viewpoint(2.0, Some("(1cm -2cm 25cm)")), "(1cm -2cm 2in)");
    for odd in ["1cm -2cm 25cm", "(1cm 2cm)", "(1cm 2cm 3cm 4cm)", ""] {
        assert_eq!(viewpoint(2.0, Some(odd)), "(0in 0in 2in)", "{odd:?}");
    }
}

/// No bevel and no turn make none; a lighting angle that says its unit is degrees holds radians.
#[test]
fn the_switches_make_the_extrusion_and_the_lighting_angle_reads_its_unit() {
    assert_eq!(Extrusion::of(&sheet(&[("BevelDepthSize", "1"), ("BevelTopType", "0")]), None), None);
    for switch in SWITCHES {
        assert!(Extrusion::of(&sheet(&[(switch, "1"), ("BevelDepthSize", "1")]), None).is_some(), "{switch}");
    }
    let mut turned = sheet(&[("BevelTopType", "1"), ("BevelTopHeight", "0.1"), ("BevelLightingType", "1")]);
    turned
        .cells
        .insert(CellName::new("BevelLightingAngle"), Cell::constant(Value::from_text(&std::f64::consts::FRAC_PI_2.to_string())).with_unit("DEG"));
    let radians = Extrusion::of(&turned, None).unwrap();
    let degrees =
        Extrusion::of(&sheet(&[("BevelTopType", "1"), ("BevelTopHeight", "0.1"), ("BevelLightingType", "1"), ("BevelLightingAngle", "90")]), None)
            .unwrap();
    assert_eq!(value(&radians, "extrusion-first-light-direction"), value(&degrees, "extrusion-first-light-direction"));
    assert_eq!(value(&degrees, "extrusion-first-light-direction"), Some("(0.5 -0.5 0.707107)"));
}

/// A solid of no thickness that is not turned is the face alone: it makes no extrusion. A depth, the height of a bevel that is on, or an angle of a turn that is on makes one.
#[test]
fn a_flat_solid_makes_no_extrusion() {
    let of = |cells: &[(&str, &str)]| Extrusion::of(&sheet(cells), None);
    for flat in [
        &[("RotationType", "7"), ("BevelMaterialType", "15"), ("BevelLightingType", "27")][..],
        &[("RotationType", "2"), ("Perspective", "1"), ("Width", "1")],
        &[("RotationType", "3"), ("RotationXAngle", "0"), ("RotationYAngle", "0.0000001")],
        &[("RotationType", "1"), ("RotationZAngle", "1")],
        &[("BevelTopType", "1"), ("BevelTopWidth", "0.1"), ("RotationXAngle", "1")],
        &[("BevelTopType", "1"), ("BevelTopHeight", "-1"), ("BevelBottomHeight", "1")],
    ] {
        assert_eq!(of(flat), None, "{flat:?}");
    }
    for solid in [
        &[("RotationType", "7"), ("BevelDepthSize", "0.05")][..],
        &[("RotationType", "1"), ("RotationYAngle", "-0.5")],
        &[("BevelBottomType", "1"), ("BevelBottomHeight", "0.05")],
    ] {
        assert!(of(solid).is_some(), "{solid:?}");
    }
}

/// Every attribute an extrusion makes is one a write takes out first, and every fingerprinted attribute but the style's colour is one of them.
#[test]
fn the_names_a_write_takes_out_cover_what_it_puts() {
    let made: Vec<Name> = made_names().collect();
    let all = sheet(&[
        ("RotationType", "2"),
        ("RotationXAngle", "1"),
        ("Perspective", "1"),
        ("Width", "1"),
        ("BevelLightingType", "13"),
        ("BevelMaterialType", "4"),
    ]);
    for (name, _) in Extrusion::of(&all, None).unwrap().attrs {
        assert!(made.contains(&name), "{}", name.1);
    }
    for (cell, names) in JUDGED {
        assert!(CELLS.contains(&cell), "{cell}");
        for name in names {
            assert!(made.contains(name) || name.1 == SECONDARY, "{}", name.1);
        }
    }
}
