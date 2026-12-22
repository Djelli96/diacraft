use diacraft_engine::draw::actions::{Dialog, own_dialog_names, testing};

use super::OWN;

fn without_opener() -> Vec<&'static str> {
    own_dialog_names().into_iter().filter(|name| !OWN.iter().any(|(known, _)| known == name)).collect()
}

/// A family that declares a dialog of its own adds its opener to [`OWN`]: a name with none would drop a shape and open nothing.
#[test]
fn every_dialog_of_its_own_that_a_master_names_has_an_opener() {
    assert_eq!(without_opener(), Vec::<&str>::new());
    let _declared = testing::declare("decision", &[], Some(Dialog::Own("nowhere")));
    assert_eq!(without_opener(), ["nowhere"], "the check finds a dialog the window cannot open");
}
