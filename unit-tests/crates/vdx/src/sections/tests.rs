use super::*;
use diacraft_doc::{SECTION_NAMES, display_section};

/// Every name in the tables is one the model's catalogue has, so that a row of the spec's tables cannot be misspelled without a word.
#[test]
fn the_tables_name_only_sections_the_catalogue_has() {
    for (element, groups) in SINGLE {
        assert!(!groups.is_empty());
        for group in groups {
            let section = display_section(group).unwrap_or_else(|| panic!("{element}: no section {group}"));
            assert!(section.element.is_none() && !section.cells.is_empty(), "{group} has cells directly under the sheet");
        }
    }
    for (element, section) in ROWS {
        assert!(SECTION_NAMES.contains(&section), "{element}: no section {section}");
    }
}

/// The cells name at the ends of their lists, and the ones it says are left out.
#[test]
fn a_cell_is_taken_in_its_own_section_and_in_no_other() {
    for (element, cell) in [
        ("XForm", "PinX"),
        ("XForm", "ResizeMode"),
        ("XForm1D", "EndY"),
        ("Align", "AlignLeft"),
        ("Align", "AlignBottom"),
        ("Line", "LineColorTrans"),
        ("Fill", "ShdwBkgnd"),
        ("Fill", "ShdwBkgndTrans"),
        ("Fill", "ShapeShdwScaleFactor"),
        ("TextBlock", "TextBkgndTrans"),
        ("TextXForm", "TxtPinX"),
        ("Event", "EventDrop"),
        ("Event", "TheText"),
        ("Protection", "LockThemeEffects"),
        ("LayerMem", "LayerMember"),
        ("StyleProp", "HideForApply"),
        ("Misc", "NoObjHandles"),
        ("Misc", "DropOnPageScale"),
        ("Misc", "GlueType"),
        ("Misc", "BegTrigger"),
        ("Misc", "EndTrigger"),
        ("Misc", "WalkPreference"),
        ("Help", "HelpTopic"),
        ("Help", "Copyright"),
        ("Group", "DontMoveChildren"),
        ("Layout", "ShapePermeableX"),
        ("Layout", "Relationships"),
        ("Foreign", "ImgHeight"),
        ("Image", "Transparency"),
        ("PageProps", "DrawingResizeType"),
        ("RulerGrid", "XRulerDensity"),
        ("RulerGrid", "YGridOrigin"),
        ("PrintProps", "PaperSource"),
        ("PageLayout", "PageShapeSplit"),
        ("DocProps", "DocLangID"),
    ] {
        let Some(Holds::Cells(groups)) = section(element) else { panic!("{element} holds cells") };
        assert!(lists(groups, cell), "{element} holds {cell}");
    }
    let Some(Holds::Cells(fill)) = section("Fill") else { panic!("Fill holds cells") };
    assert!(!lists(fill, "PinX") && !lists(fill, "Nonsense"));
    assert_eq!(section("GlueInfo"), None, "no edition of the format has this element");
}

#[test]
fn a_row_takes_the_cells_the_index_lists_and_no_legacy_one() {
    for name in ["Font", "Color", "Size", "LangID", "DoubleStrikethrough"] {
        assert_eq!(row_cell("Char", "Character", name), Some(name));
    }
    for name in ["Highlight", "Locale", "LocalizeFont", "Perpendicular", "RTLText", "UseVertical"] {
        assert_eq!(row_cell("Char", "Character", name), None, "{name}");
    }
    assert_eq!(row_cell("Control", "Control", "XCon"), Some("XCon"));
    assert_eq!(row_cell("Control", "Control", "ConX"), None, "another writer's spelling");
    assert_eq!(row_cell(CONNECTION_ABCD, "Connection", "A"), Some("DirX"));
    assert_eq!(row_cell(CONNECTION_ABCD, "Connection", "D"), Some("AutoGen"));
    assert_eq!(row_cell("Scratch", "Scratch", "A"), Some("A"));
    for row in GEOMETRY_ROWS {
        assert_eq!(geometry_row(row), Some(row));
    }
    assert_eq!(geometry_row("RelMoveTo"), None, "a row type the format does not have");
    assert!(geometry_row_cell("X") && geometry_row_cell("E") && !geometry_row_cell("NoFill"));
    assert!(geometry_cell("NoQuickDrag") && !geometry_cell("X"));
}

#[test]
fn a_legacy_cell_is_one_of_six_in_a_char_row() {
    for name in ["Highlight", "Locale", "LocalizeFont", "Perpendicular", "RTLText", "UseVertical"] {
        assert!(is_legacy_char_cell("Char", name), "{name}");
        assert!(!is_legacy_char_cell("Para", name) && !is_legacy_char_cell("Tab", name), "{name}");
    }
    for name in ["Leader", "ConX", "Font", "Size", ""] {
        assert!(!is_legacy_char_cell("Char", name), "{name}");
    }
}
