    for (open, close, outline, stands_for) in [
        ("[", "]", Outline::Process, None),
        ("(", ")", Outline::Rounded, Some("round")),
        ("([", "])", Outline::Terminator, None),
        ("[[", "]]", Outline::Subroutine, None),
        ("[(", ")]", Outline::Cylinder, None),
        ("((", "))", Outline::Circle, None),
        (">", "]", Outline::Asymmetric, Some("odd")),
        ("{", "}", Outline::Decision, None),
        ("{{", "}}", Outline::Hexagon, None),
        ("[/", "/]", Outline::LeanRight, None),
        ("[\\", "\\]", Outline::LeanLeft, None),
        ("[/", "\\]", Outline::Trapezoid, None),
        ("[\\", "/]", Outline::ManualOperation, None),
        ("(((", ")))", Outline::DoubleCircle, Some("double circle")),
    ] {
    for (name, outline, is_exact) in [
        ("rect", Outline::Process, true),
        ("db", Outline::Cylinder, true),
        ("docs", Outline::Documents, true),
        ("lined-cylinder", Outline::Cylinder, false),
        ("stop", Outline::Circle, false),
        ("f-circ", Outline::FilledCircle, false),
        ("flip-tri", Outline::FlippedTriangle, true),
        ("text", Outline::Text, true),
        ("card", Outline::Process, false),
        ("DB", Outline::Process, false),
        ("no such shape", Outline::Process, false),
    ] {
        let asked = named(name);
        assert_eq!((asked.outline, asked.stands_for), (outline, (!is_exact).then_some(name)), "{name}");
    }
}
