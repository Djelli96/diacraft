use egui::{Context, Id, Key, Modifiers, RichText, TextEdit, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::insert_links::{MAX_CHARS, Row, heading};
use crate::theme::{self, Tokens, size};
enum Zoom {
/// The Zoom list, in the order it is shown (R24 (b)). **Provisional** (census ask 2): the order on screen was not read, and what Page and Width write is unknown, so DiaCraft lists them greyed.
impl Zoom {
    fn label(self) -> String {
    fn available(self) -> bool {
        !matches!(self, Zoom::NotRead(_))
    }
}
    page: usize,
    shape: String,
    zoom: Zoom,
    /// The person chose from the Zoom list, so Default Zoom takes a zoom away.
    zoom_chosen: bool,
    /// A frame has passed since the press that opened the picker, which is not to act on it too.
    waited: bool,
}

    fn write_into(&self, row: &mut Row, pages: &[String]) {
                crate::widgets::dialog_help(ui, "hyperlink_target", None);
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            cancel = true;
        }
        if !typing && !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
mod tests {
        for extra in [
            "",
            "zoom=",
            "zoom=9",
            "zoom=401",
            "zoom=0",
            "zoom=+150",
            "zoom=-150",
            "zoom=1.5",
            "zoom=150 ",
            "Zoom=150",
            "x=41&y=7",
            "zoom=99999999999",
        ] {
}

#[cfg(kani)]
mod kani_proofs {
    //! The zoom a link's `ExtraInfo` asks a follow for (`zoom_of` (b)), on short ASCII texts. Harnesses:
}
