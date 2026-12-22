use super::*;

#[test]
fn a_notice_ends_its_lifetime_after_it_is_shown_and_never_wraps() {
    assert_eq!(ends_at(Duration::ZERO), LIFETIME);
    assert_eq!(ends_at(Duration::from_secs(3)), Duration::from_secs(3) + LIFETIME);
    assert_eq!(ends_at(Duration::MAX), Duration::MAX, "held at the end of time");
}

#[test]
fn a_change_or_a_window_command_ends_a_notice_and_a_query_or_an_unknown_id_does_not() {
    for id in ["file.new", "shape.drop", "edit.undo", "snap.set", "view.zoomIn", "window.pane", "page.select"] {
        assert!(ends_a_notice(id), "{id}");
    }
    for id in ["document.inspect", "file.status", "app.version", "template.list", "no.such.command"] {
        assert!(!ends_a_notice(id), "{id}");
    }
}
