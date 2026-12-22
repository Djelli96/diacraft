use super::marks;

/// `raw` without its marks.
fn text(raw: &str) -> String {
    let marks = marks(raw);
    raw.char_indices().filter(|(at, _)| !marks[*at]).map(|(_, c)| c).collect()
}

#[test]
fn marks_in_pairs_go_and_others_stay() {
    for (raw, shown) in [
        ("**bold**", "bold"),
        ("__bold__", "bold"),
        ("*italic* and _italic_", "italic and italic"),
        ("***both***", "both"),
        ("**a _b_ c**", "a b c"),
        ("*a **b** c*", "a b c"),
        ("2 * 3 * 4", "2 * 3 * 4"),
        ("snake_case_name", "snake_case_name"),
        ("**open", "**open"),
        ("close**", "close**"),
        ("**x*", "*x"),
        ("*x**", "x*"),
        ("*a _b* c_", "a _b c_"),
        ("** **", "** **"),
        ("", ""),
        ("****", "****"),
    ] {
        assert_eq!(text(raw), shown, "{raw}");
    }
}

#[test]
fn many_open_marks_cost_one_look_each() {
    let raw = "*a _b ".repeat(50_000) + "c* d_";
    assert_eq!(marks(&raw).iter().filter(|is_mark| **is_mark).count(), 4);
}
