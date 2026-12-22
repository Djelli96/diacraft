//! The **Customize Status Bar** menu: a right click anywhere on the status bar opens it,
//! and it lists fifteen items in the census's order, each ticked or clear, with a value at the right of Page Number, Language,
//! Permissions, Macro Recording and Zoom, and of Length while a 1-D shape is selected. A click on an item turns it (`window.statusBar`) and the menu
//! stays open; Escape or a click outside it closes it.
//!
//! **Length** is the field a 1-D shape selected shows in place of Width and Height. **Permissions** and **Upload Status** are ticked
//! and cleared as the others are and show nothing on the bar: DiaCraft restricts no drawing, so Permissions reads Off, and it uploads nothing
//! **View Shortcuts** is the Presentation Mode button alone, **Switch Windows** the button that opens the menu of
//! the open drawing windows (DiaCraft has one, marked), **Pan & Zoom Window** the button that opens and closes that pane, and **Zoom
//! Slider** the slider with its minus and plus buttons.
//!
//! **The choice is one of the person's settings** (`[interface.status_bar]` of `config.toml`, [`StatusBarPrefs`]), kept through the window's settings
//! store, and never the drawing's: no cell, no undo step and no unsaved mark. A window with no settings keeps it for as long as it runs. A first run
//! ticks every item but Pan & Zoom Window.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, label_colour, paint_button_bg};
/// What the Macro Recording item says: DiaCraft records no macros (the owner's ruling).
pub enum StatusItem {
pub struct StatusBarPrefs {
    pub fn size_fields(self, summary: &str) -> Option<String> {
    /// Which page of how many the drawing area shows, counting from 1 in the order of the tabs, without choosing the page as [`DiacraftApp::page_position`] does.
        let order = crate::page_tabs::tab_order(doc);
            let shown = crate::status_bar::elided(ui, value, &font, t.text_dim, room);
        let shown = crate::status_bar::elided(ui, name, &font, label_colour(t, true), rect.right() - 10.0 - (rect.left() + MARK));
mod tests {
}
