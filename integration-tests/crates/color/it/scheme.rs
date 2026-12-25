//! The twelve theme colour slots and the mapped aliases.

use diacraft_color::SchemeSlot;

#[test]
fn scheme_slots() {
    use SchemeSlot as S;
    for slot in [S::Dk1, S::Lt1, S::Dk2, S::Lt2, S::Accent1, S::Accent2, S::Accent3, S::Accent4, S::Accent5, S::Accent6, S::Hlink, S::FolHlink] {
        assert_eq!(SchemeSlot::from_xml(slot.xml_name()), Some(slot));
    }
    assert_eq!(SchemeSlot::from_xml("phClr"), Some(SchemeSlot::PhClr));
    assert_eq!(SchemeSlot::from_xml("accent7"), None);
}
