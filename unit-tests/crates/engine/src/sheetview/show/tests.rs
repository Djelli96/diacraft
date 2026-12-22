use super::*;

fn facts(kind: SheetKind) -> Facts {
    Facts {
        kind,
        master_page: false,
        group: false,
        foreign: false,
        one_d: false,
        alignment: false,
        text_transform: false,
        layer_member: false,
        held: HashSet::new(),
    }
}

#[test]
fn a_shape_shows_its_groups_but_the_ones_its_kind_and_cells_leave_out() {
    let plain = facts(SheetKind::Shape);
    for shown in ["Shape Transform", "Protection", "Glue Info", "Image Properties", "Theme Properties"] {
        assert!(group_shown(shown, &plain, false), "{shown}");
    }
    for hidden in [
        "1-D Endpoints",
        "Alignment",
        "Group Properties",
        "Foreign Image Info",
        "Text Transform",
        "Layer Membership",
        "Page Properties",
        "Document Properties",
    ] {
        assert!(!group_shown(hidden, &plain, false), "{hidden}");
    }
    assert!(group_shown("Group Properties", &Facts { group: true, ..facts(SheetKind::Shape) }, false));
    assert!(group_shown("Group Properties", &plain, true), "all shows what the rules leave out");
    assert!(!group_shown("Page Properties", &plain, true), "but not another kind's head");
}

#[test]
fn a_style_a_page_and_the_document_show_their_head_and_what_they_hold() {
    let mut style = facts(SheetKind::Style);
    assert!(group_shown("Style Properties", &style, false) && group_shown("Group Properties", &style, false));
    assert!(!group_shown("Line Format", &style, false));
    style.held.insert("Line Format");
    assert!(group_shown("Line Format", &style, false));
    let page = facts(SheetKind::Page);
    assert!(group_shown("Ruler & Grid", &page, false) && group_shown("Print Properties", &page, false));
    let master_page = Facts { master_page: true, ..facts(SheetKind::Page) };
    assert!(!group_shown("Ruler & Grid", &master_page, false) && group_shown("Page Layout", &master_page, false));
    assert!(!group_shown("Shape Transform", &page, false) && group_shown("Shape Transform", &page, true));
    assert!(group_shown("Document Properties", &facts(SheetKind::Document), false));
    assert!(!group_shown("Document Properties", &page, false));
}
