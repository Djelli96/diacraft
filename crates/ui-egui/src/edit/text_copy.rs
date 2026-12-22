//! Copy and Cut of selected label text (the owner's Q45 (a)).
//!
//! The text box is egui's, and egui does all a person sees of a copy or a cut: it takes the characters selected, and for a cut takes them out of the box, leaves
//! the caret where they were and keeps the change in the box's own undo. What it would put on the system clipboard is plain text. So the window lets egui do
//! that, reads back which characters egui took ([`Watch`]), and puts the engine's offers for those characters there in place of egui's copy: Rich Text Format
//! on a desktop and HTML in a browser, with the plain text beside either, and the value of a field the selection covers (`system_clipboard/label_text.rs`).
//!
//! Nothing is sent to the drawing: the offers are read for the text as it will be once the box's change is sent ([`changed_range`]), and a cut is sent with the
//! rest of the edit, as one step of Undo. A new text box is no shape yet and has no formatting to read: its copy stays egui's.
//!
//! **Home > Copy and Cut do the same while characters are selected in the box**. The command does not copy: it asks the box
//! ([`Asked`]), and when the box is next drawn it is handed the event its key sends, so that a press on the ribbon copies or cuts as Ctrl+C or Ctrl+X do.
use egui::text::CCursorRange;
use egui::{Context, Event, Id, OutputCommand};
pub(super) enum Asked {
    /// the caller to take out of the frame once the box has read it ([`take_back`]).
    pub(super) fn hand_over(self, ctx: &Context, field: Id, selected: Option<(usize, usize)>) -> Event {
            super::text_menu::select_again(ctx, field, selected);
/// Takes the event the box was handed ([`Asked::hand_over`]) out of the frame, once the box has read it: it is the box's alone.
pub(super) fn take_back(ctx: &Context, handed: Option<Event>) {
/// A frame in which the box is asked to copy or cut, as the box was before egui handled it.
pub(super) struct Watch {
/// What egui took from the box in a frame.
pub(super) struct Taken {
    pub(super) fn of(ctx: &Context, text: &str) -> Option<Watch> {
    pub(super) fn taken(self, ctx: &Context, after: &str, cursor: Option<CCursorRange>) -> Option<Taken> {
    pub(super) fn copy_label_text(&mut self, ctx: &Context, taken: &Taken) {
#[cfg(kani)]
mod kani_proofs {
}
