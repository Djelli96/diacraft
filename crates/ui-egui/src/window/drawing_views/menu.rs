//! The rows of the Switch Windows menu, which the ribbon and the status bar both list: one for each view in the order they were opened, the one in front ticked.

use super::{DiacraftApp, ViewId};

/// A row of the menu.
pub(crate) struct Row {
    pub id: ViewId,
    /// The view's name with its number: the drawing's name alone while it has one view.
    pub title: String,
    /// The view is in front.
    pub active: bool,
}

impl DiacraftApp {
    /// The rows of the menu, in the order the views were opened.
    pub(crate) fn view_rows(&self) -> Vec<Row> {
        let active = self.ui.drawing_views.active();
        self.ui.drawing_views.ids().filter_map(|id| self.view_name(id).map(|title| Row { id, title, active: id == active })).collect()
    }

    /// Brings the view `id` of a row to the front, and says in the status bar why it could not be.
    pub(crate) fn show_view_of_row(&mut self, id: ViewId) {
        if let Err(error) = self.execute("window.showView", &serde_json::json!({"view": id})) {
            self.set_notice(&error.to_string());
        }
    }

    /// Closes the window in front, from the menu's last row, and says in the status bar why it could not be.
    pub(crate) fn close_view_of_menu(&mut self) {
        if let Err(error) = self.execute("window.closeView", &serde_json::json!({})) {
            self.set_notice(&error.to_string());
        }
    }
}
