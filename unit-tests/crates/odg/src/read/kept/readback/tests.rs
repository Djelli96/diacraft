use super::*;

#[test]
fn each_attribute_the_save_writes_is_read_by_the_parser_the_reader_uses_for_it() {
    for (ns, local, good, bad) in [
        (Ns::Svg, "x", "1.5cm", "1.5"),
        (Ns::Svg, "width", "10mm", "wide"),
        (Ns::Svg, "cy", "-3pt", "1 cm"),
        (Ns::Draw, "transform", "rotate(0.5) translate(1cm 2cm)", "rotate(0.5"),
        (Ns::Draw, "z-index", "12", "1.5"),
        (Ns::Draw, "start-glue-point", "3", "-1"),
        (Ns::Svg, "viewBox", "0 0 100 100", "0 0 0 100"),
        (Ns::Svg, "d", "M 0 0 L 1 1", "M 0 0 Q"),
        (Ns::Draw, "marker-start-width", "6.54pt", "wide"),
        (Ns::Draw, "marker-end-width", "9.42pt", "6.54"),
        (Ns::Draw, "marker-start-center", "true", "maybe"),
        (Ns::Draw, "marker-end-center", "false", "1.5"),
        (Ns::Fo, "font-size", "12pt", "big"),
        (Ns::Fo, "font-size", "150%", "1.5.5"),
        (Ns::Fo, "text-indent", "-0.5cm", "indented"),
    ] {
        assert!(reads(ns, local, good), "{local}: {good}");
        assert!(!reads(ns, local, bad), "{local}: {bad}");
    }
    // An attribute the reader takes as any text, and one it does not read.
    assert!(reads(Ns::Draw, "start-shape", ""));
    assert!(reads(Ns::Draw, "name", "anything"));
}
