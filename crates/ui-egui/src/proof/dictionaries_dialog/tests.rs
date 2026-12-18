use serde_json::json;

use super::*;

fn app_with_dictionaries(names: &[&str]) -> DiacraftApp {
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None);
    for name in names {
        app.execute("dictionary.new", &json!({"name": name})).expect("a dictionary");
    }
    app
}

fn open_list(app: &mut DiacraftApp) -> DictionariesDialog {
    let mut dialog = DictionariesDialog::default();
    app.read_dictionaries(&mut dialog);
    dialog
}

fn marked(dialog: &DictionariesDialog) -> Option<&Entry> {
    dialog.list.get(dialog.selected)
}

#[test]
fn changing_the_default_keeps_the_mark_on_the_same_dictionary() {
    let mut app = app_with_dictionaries(&["A", "B"]);
    let mut dialog = open_list(&mut app);
    assert!(marked(&dialog).is_some_and(|d| d.name == "A" && d.default), "A starts as the default: {:?}", marked(&dialog));
    dialog.selected = dialog.list.iter().position(|d| d.name == "B").expect("B is listed");
    app.perform_on_dictionaries(&mut dialog, Action::MakeDefault).expect("B becomes the default");
    assert!(marked(&dialog).is_some_and(|d| d.name == "B" && d.default), "B is still marked once it moves to the first row: {:?}", marked(&dialog));
    app.perform_on_dictionaries(&mut dialog, Action::EditWords).expect("the words of the marked dictionary open");
    assert_eq!(dialog.editing.as_ref().map(|w| w.name.as_str()), Some("B"), "Edit Word List acts on B");
    app.perform_on_dictionaries(&mut dialog, Action::Back).expect("back to the list");
    app.perform_on_dictionaries(&mut dialog, Action::Remove).expect("the marked dictionary is removed");
    assert_eq!(dialog.list.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["A"], "Remove acts on B, not on A");
}

#[test]
fn a_mark_whose_file_is_gone_falls_back_to_its_row() {
    let mut app = app_with_dictionaries(&["A", "B", "C"]);
    let mut dialog = open_list(&mut app);
    dialog.selected = dialog.list.iter().position(|d| d.name == "B").expect("B is listed");
    app.perform_on_dictionaries(&mut dialog, Action::Remove).expect("B is removed");
    assert_eq!(marked(&dialog).map(|d| d.name.as_str()), Some("C"), "the row number is kept when the marked file is gone");
}
