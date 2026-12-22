use super::*;

#[test]
fn the_note_is_a_line_for_each_class_with_its_count_after_what_it_means() {
    let mut counts = BTreeMap::new();
    assert!(not_kept_lines(&counts).is_empty());
    counts.insert("font_declaration", 0);
    assert!(not_kept_lines(&counts).is_empty(), "a count of 0 says nothing");
    counts.insert("font_declaration", 100_000);
    counts.insert("element_kind", 1);
    assert_eq!(
        not_kept_lines(&counts),
        [
            NOT_KEPT_HEAD,
            "1 form control, which DiaCraft keeps only as a placeholder and a copy writes as a plain shape",
            "100000 font declarations that repeat a name, which DiaCraft's one table of fonts holds once",
        ]
    );
}

#[test]
fn every_line_fits_the_window_s_line_whatever_the_count() {
    let mut counts: BTreeMap<&'static str, u64> = NOT_KEPT_CLASSES.iter().map(|(c, ..)| (*c, u64::MAX)).collect();
    counts.insert("some_new_class_of_markup", u64::MAX);
    let lines = not_kept_lines(&counts);
    assert_eq!(lines.len(), NOT_KEPT_CLASSES.len() + 2);
    for line in &lines {
        assert!(line.chars().count() <= NOT_KEPT_LINE_CHARS, "{} characters: {line}", line.chars().count());
        assert!(!line.contains('\n'));
    }
    assert_eq!(lines.last().unwrap(), &format!("{} of some new class of markup that no part of the drawing holds", u64::MAX));
}
