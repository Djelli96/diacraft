use super::*;

#[test]
fn panes_open_close_and_share_a_space() {
    let mut s = PanesState::default();
    s.open(Pane::SizePosition);
    s.open(Pane::PanZoom);
    s.open(Pane::SizePosition);
    assert_eq!(s.layout(), [["size_position"], ["pan_zoom"]]);
    assert!(s.dock(Pane::PanZoom, Some(Pane::SizePosition)));
    assert_eq!(s.layout(), [vec!["size_position", "pan_zoom"]], "the second is a tab of the first, and on top");
    assert_eq!(s.spaces[0].active, 1);
    assert!(!s.dock(Pane::FormatShape, Some(Pane::DrawingExplorer)), "nothing to share with");
    assert!(!s.is_open(Pane::FormatShape));
    s.close(Pane::SizePosition);
    assert_eq!(s.layout(), [["pan_zoom"]]);
    assert!(s.dock(Pane::PanZoom, None));
    s.open(Pane::FormatShape);
    s.move_space(Pane::FormatShape, true);
    assert_eq!(s.layout(), [["format_shape"], ["pan_zoom"]]);
    s.move_space(Pane::FormatShape, true);
    assert_eq!(s.layout()[0], ["format_shape"], "the top space does not go higher");
    s.close(Pane::FormatShape);
    s.close(Pane::PanZoom);
    assert!(s.spaces.is_empty());
}
