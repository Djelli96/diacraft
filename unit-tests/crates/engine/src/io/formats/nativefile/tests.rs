use super::*;

#[test]
fn the_kinds_and_their_extensions_are_one_table() {
    for kind in Kind::ALL {
        assert_eq!(kind.extension(), format!(".{}", variant_word(kind)));
        assert_eq!(kind_of_extension(variant_word(kind)), Some(kind));
        assert_eq!(kind_of_extension(&variant_word(kind).to_ascii_uppercase()), Some(kind), "in any case");
    }
    assert_eq!(kind_of_extension("vsdx"), None);
    assert_eq!(kind_of_extension(""), None);
    assert_eq!(kind_of_extension("diacraft-stencils"), None);
}

#[test]
fn a_name_that_is_the_kinds_says_nothing_and_another_is_told() {
    assert_eq!(extension_note(Kind::Drawing, "diacraft"), None);
    assert_eq!(extension_note(Kind::Stencil, "DIACRAFT-STENCIL"), None);
    let note = extension_note(Kind::Drawing, "vsdx").unwrap();
    assert!(note.contains(".vsdx") && note.contains("DiaCraft drawing") && note.contains(".diacraft"), "{note}");
    // A stencil called a drawing's name is a stencil, which a name that is another kind's does not change.
    assert!(extension_note(Kind::Stencil, "diacraft").unwrap().contains("stencil"));
    // Nothing from the name that a terminal would act on.
    let hostile = extension_note(Kind::Drawing, "\u{1b}[31mx").unwrap();
    assert!(!hostile.contains('\u{1b}'), "{hostile:?}");
}

#[test]
fn the_decision_compares_two_stamps_and_has_nothing_else_to_look_at() {
    let (a, b) = (Stamp(7), Stamp(8));
    assert_eq!(content_unchanged(Some(a), Some(a)), Some(true));
    assert_eq!(content_unchanged(Some(a), Some(b)), Some(false));
    assert_eq!(content_unchanged(None, Some(a)), None);
    assert_eq!(content_unchanged(Some(a), None), None);
    assert_eq!(content_unchanged(None, None), None);
}

#[test]
fn a_pass_that_does_not_fit_beside_what_is_held_is_not_made() {
    // The figures, as literals and not as the constants they come from, so that a change of one of them is seen: a tree of the most items the XML reader takes (6,000,000 at 160 bytes
    // each, 960,000,000), the tables of the check (64 MiB, 67,108,864) and what a process has (256 MiB, 268,435,456) are what a pass holds beside the model.
    assert_eq!(STAMP_PEAK_BYTES, 960_000_000 + 67_108_864 + 268_435_456);
    assert_eq!(STAMP_PEAK_BYTES, 1_295_544_320);
    // The address space is 3,072,000,000 bytes (a test's `ulimit -v 3000000`), less a twentieth to spare, 2,918,400,000: what is left of it beside a pass is 1,622,855,680.
    assert_eq!(ADDRESS_SPACE_BYTES, 3_072_000_000);
    assert!(stamp_fits(0));
    assert!(stamp_fits(1 << 30));
    assert!(stamp_fits(1_622_855_680), "as much as fits is enough");
    assert!(!stamp_fits(1_622_855_681), "one more is not");
    assert!(!stamp_fits(2_000_000_000));
    assert!(!stamp_fits(u64::MAX), "a count that cannot be held does not wrap");
    let doc = Document::new_blank();
    assert!(stamp_of(&doc, 1_622_855_681).is_none());
    let (stamp, cost) = stamp_of(&doc, 0).unwrap();
    assert_eq!(cost.parts, 1 + doc.pages.len() as u64 + doc.masters.len() as u64);
    assert_eq!(stamp_of(&doc, 1_622_855_680).map(|(s, _)| s), Some(stamp), "the stamp is a function of the content, and the same at the edge");
}
