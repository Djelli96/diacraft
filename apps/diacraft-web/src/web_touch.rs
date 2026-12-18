//! A phone's on-screen keyboard. It exists on `wasm32` only, and is one of the places that touch the DOM.
//!
//! The window edits a shape's text on the third tap. The web runner gives its hidden text field the keyboard from the next frame, and some browsers raise the
//! keyboard only for a focus made while the touch that asked for it is being handled. So a listener on the canvas, which runs before the runner's own handler on
//! the document, focuses that field while a finger is lifted whenever the window says the lift will open a text.
//!
//! **The field is the web runner's**, the element after the canvas. When that is not the field it was (another version of the runner), nothing is done: the
//! keyboard then comes on the next tap on the text. Nothing here may panic (WebAssembly aborts on a panic).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use wasm_bindgen::JsCast as _;
use wasm_bindgen::closure::Closure;
use web_sys::{HtmlCanvasElement, HtmlInputElement};

/// Focuses the runner's text field when a finger is lifted from `canvas` and `wanted` is set.
pub fn install(canvas: &HtmlCanvasElement, wanted: Arc<AtomicBool>) {
    let field_of = canvas.clone();
    let handler = Closure::<dyn FnMut()>::new(move || {
        if !wanted.load(Ordering::Relaxed) {
            return;
        }
        if let Some(field) = text_field(&field_of)
            && field.focus().is_err()
        {
            log::warn!("diacraft-web: the text field would not take the keyboard");
        }
    });
    if canvas.add_event_listener_with_callback("touchend", handler.as_ref().unchecked_ref()).is_err() {
        log::warn!("diacraft-web: no listener for the keyboard of a phone");
        return;
    }
    // The listener lives as long as the page.
    handler.forget();
}

/// The web runner's text field: the input after the canvas that asks for no capitals.
fn text_field(canvas: &HtmlCanvasElement) -> Option<HtmlInputElement> {
    let next = canvas.next_element_sibling()?.dyn_into::<HtmlInputElement>().ok()?;
    (next.get_attribute("autocapitalize").as_deref() == Some("off")).then_some(next)
}
