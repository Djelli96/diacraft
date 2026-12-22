use super::{Font, read};

#[test]
fn a_name_is_a_family_and_a_style() {
    let table = [
        ("Times-Roman", "Times", false, false),
        ("Times New Roman", "Times New Roman", false, false),
        ("Times New Roman Bold", "Times New Roman", true, false),
        ("Helvetica-BoldOblique", "Helvetica", true, true),
        ("Courier-Bold", "Courier", true, false),
        ("Arial Bold Italic", "Arial", true, true),
        ("times:italic", "times", false, true),
        ("Comic Sans MS", "Comic Sans MS", false, false),
        ("DejaVu Sans:bold:italic", "DejaVu Sans", true, true),
        ("Avant-Garde", "Avant-Garde", false, false),
        ("Bold", "Times", true, false),
        ("courier-BOLD", "courier", true, false),
    ];
    for (name, family, bold, italic) in table {
        assert_eq!(read(name), Some(Font { family: family.to_owned(), bold, italic }), "{name}");
    }
}

#[test]
fn a_name_no_font_has_is_none() {
    assert_eq!(read("a\nb"), None);
    assert_eq!(read(&"x".repeat(256)), None);
    assert!(read(&"x".repeat(255)).is_some());
}
