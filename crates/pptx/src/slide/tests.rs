use diacraft_opc::xml::{El, parse};

use super::*;

/// The picture's box for each page size, within 1 EMU.
#[test]
fn portrait_and_landscape_are_fitted_without_stretching() {
    for (size, expected) in [
        ((11.0, 8.5), (2_472_017, 1_028_700, 7_247_965, 5_600_700)),
        ((8.5, 11.0), (3_932_093, 1_028_700, 4_327_814, 5_600_700)),
        ((16.0, 9.0), (1_117_600, 1_028_700, 9_956_800, 5_600_700)),
        ((24.0, 4.0), (457_200, 2_889_250, 11_277_600, 1_879_600)),
        ((1.0, 1.0), (3_295_650, 1_028_700, 5_600_700, 5_600_700)),
        ((100.0, 0.5), (457_200, 3_800_856, 11_277_600, 56_388)),
    ] {
        let Area { x, y, cx, cy } = fit(size).unwrap();
        for (got, want) in [(x, expected.0), (y, expected.1), (cx, expected.2), (cy, expected.3)] {
            assert!(got.abs_diff(want) <= 1, "{size:?}: {got} is not {want}");
        }
    }
}

#[test]
fn a_page_of_any_size_has_a_box_in_the_picture_area() {
    let sizes = [f64::MIN_POSITIVE, 1e-300, 1e-9, 0.5, 1.0, 8.5, 1e6, 1e300, f64::MAX];
    for w in sizes {
        for h in sizes {
            let Area { x, y, cx, cy } = fit((w, h)).unwrap();
            assert!(cx >= 1 && cy >= 1, "{w} by {h}");
            assert!(x >= PICTURE.x && x + cx <= PICTURE.x + PICTURE.cx && y >= PICTURE.y && y + cy <= PICTURE.y + PICTURE.cy, "{w} by {h}");
            assert!(cx == PICTURE.cx || cy == PICTURE.cy, "one side fills the area: {w} by {h}");
        }
    }
}

#[test]
fn a_size_that_is_no_size_has_no_box() {
    for size in [(0.0, 1.0), (1.0, 0.0), (-1.0, 1.0), (f64::NAN, 1.0), (1.0, f64::INFINITY)] {
        assert_eq!(fit(size), None, "{size:?}");
    }
}

fn read(title: &str, description: &str) -> El {
    parse(part(&Slide { title, description, size: (11.0, 8.5), hidden: false, png: b"" }).unwrap().as_bytes()).unwrap()
}

fn find<'a>(root: &'a El, name: &str) -> Option<&'a El> {
    let mut pending = vec![root];
    while let Some(el) = pending.pop() {
        if el.name == name {
            return Some(el);
        }
        pending.extend(el.elements());
    }
    None
}

fn title_of(root: &El) -> String {
    find(root, "a:t").unwrap().text()
}

/// A name of any characters is read back whole, a control character as a space.
#[test]
fn a_title_is_the_name_whole() {
    assert_eq!(title_of(&read(r#"<b>A & "B"</b>"#, "x")), r#"<b>A & "B"</b>"#);
    assert_eq!(title_of(&read("A\u{7}B", "x")), "A B");
    assert_eq!(title_of(&read("A\tB\nC\rD\u{85}E\u{ffff}F", "x")), "A B C D E F");
    assert_eq!(title_of(&read("  ", "x")), "  ");
}

/// The size of the title by the length of the name.
#[test]
fn a_long_title_is_smaller() {
    for (length, size) in
        [(31, None), (32, Some("1800")), (80, Some("1800")), (81, Some("1200")), (180, Some("1200")), (181, Some("1000")), (255, Some("1000"))]
    {
        for letter in ["W", "\u{5b57}"] {
            let name = letter.repeat(length);
            let slide = read(&name, "x");
            assert_eq!(title_of(&slide), name);
            assert_eq!(find(&slide, "a:rPr").and_then(|el| el.attr("sz")), size, "{length} characters");
        }
    }
}

/// The description keeps its line ends and is cut at 2,000 characters.
#[test]
fn a_description_keeps_its_lines() {
    let description = |text: &str| {
        let slide = read("x", text);
        let picture = find(&slide, "p:nvPicPr").unwrap().child("cNvPr").unwrap();
        picture.attr("descr").unwrap().to_owned()
    };
    assert_eq!(description("Line 1\nLine 2"), "Line 1\nLine 2");
    assert_eq!(description("A\tB\r\nC \"<&>\" \u{7}D"), "A\tB\r\nC \"<&>\"  D");
    assert_eq!(description(&"&".repeat(2_001)), "&".repeat(2_000));
}
