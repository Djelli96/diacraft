use super::*;

#[test]
fn the_log_says_when_a_file_dialog_opens_and_when_it_closes() {
    assert_eq!(dialog_change(None, Some(FileDialog::Save)), ["The Save As dialog opened."]);
    assert_eq!(dialog_change(Some(FileDialog::Save), None), ["The Save As dialog closed."]);
    assert_eq!(dialog_change(Some(FileDialog::Save), Some(FileDialog::Export)), ["The Save As dialog closed.", "The Export dialog opened."]);
    assert!(dialog_change(Some(FileDialog::Open), Some(FileDialog::Open)).is_empty(), "nothing while the same one stays open");
    assert!(dialog_change(None, None).is_empty());
}
