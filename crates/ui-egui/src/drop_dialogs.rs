//! The dialog a master asks the window for (ours): after a drop a person makes, and for a menu item that opens one. A command opens nothing: `shape.drop` and
//! `shape.run_action` name no window, and a program uses the command the dialog sends.

use diacraft_engine::draw::actions::{Dialog, drop_dialog};
use serde_json::json;

use crate::app::DiacraftApp;

/// Opens a family's dialog for a shape: the window, the page and the shape's `ID`.
pub(crate) type Opener = fn(&mut DiacraftApp, u32, u32);

/// The dialogs a stencil family owns, by the name its masters declare (`Dialog::Own`), with what opens each.
pub(crate) const OWN: &[(&str, Opener)] = &[
    // The data callouts' Configure Callout.
    ("callout_fields", DiacraftApp::open_callout_fields),
    // A site map node's Modify Shape Text... opens the box where its words are typed.
    ("shape_text", DiacraftApp::start_text),
    // The Schedule stencils' Calendar, Gantt Chart and Timeline dialogs (`schedule_dialogs.rs`).
    ("calendar", DiacraftApp::open_schedule_dialog),
    ("gantt_chart", DiacraftApp::open_schedule_dialog),
    ("timeline", DiacraftApp::open_schedule_dialog),
    // The Controls stencil's Hyperlink opens the hyperlink editor on a hand drop.
    ("hyperlinks", DiacraftApp::open_links_of),
    // A position's Arrange Subordinates... and Change Picture....
    ("org_arrange", DiacraftApp::open_org_arrange),
    ("org_picture", DiacraftApp::open_org_picture),
    // A plant's Repeat Plants... opens the card of its block (`garden_dialogs.rs`).
    (diacraft_engine::draw::garden::REPEAT_PLANTS_DIALOG, DiacraftApp::open_repeat_plants),
];

impl DiacraftApp {
    /// Opens the hyperlink editor for the shape `id` of `page`, which is selected for it.
    pub(crate) fn open_links_of(&mut self, _page: u32, id: u32) {
        self.select(&[id]);
        if let Err(e) = self.open_links() {
            self.set_notice(&crate::shape_data::words(&e));
        }
    }

    /// After a person dropped the shapes `ids` on `page` (a drag, Ctrl+Enter, a drop on an AutoConnect arrow): **one** dialog at the most, that of the first shape whose master declares one,
    /// else the values each shape's master asks for on drop, one card after another (every master inserted is asked for). Cancel keeps the shapes as they fell, and
    /// records nothing.
    pub(crate) fn after_user_drop(&mut self, page: u32, ids: &[u32]) {
        let declared = self.session.document().and_then(|doc| ids.iter().find_map(|id| drop_dialog(doc, page, *id).map(|dialog| (*id, dialog))));
        match declared {
            Some((id, dialog)) => self.open_shape_dialog(page, id, dialog),
            None => self.ask_for_inserted_data(page, Vec::from(ids).into_iter()),
        }
    }

    /// Opens `dialog` for the shape `id` of `page`. Nothing while a card waits for an answer: it is neither replaced nor stacked.
    pub(crate) fn open_shape_dialog(&mut self, page: u32, id: u32, dialog: Dialog) {
        if self.is_modal_open() {
            return;
        }
        match dialog {
            Dialog::ShapeData(rows) => self.ask_for_rows(page, id, rows),
            Dialog::LineEnds => {
                self.select(&[id]);
                if let Err(e) = self.execute("format.options", &json!({})) {
                    self.set_notice(&crate::shape_data::words(&e));
                }
            }
            Dialog::Own(name) => {
                if let Some((_, open)) = OWN.iter().find(|(known, _)| *known == name) {
                    open(self, page, id);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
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
}
