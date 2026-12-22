//! Insert, Text, Symbol: a character picker.
//!
//! **What the specification gives** is little ("Symbol", an Omega button with an arrow, greyed out with nothing selected or not editing text; by its ids a gallery of symbols and a More
//! Symbols dialog; no page or image shows either). So **the contents are ours**: the Symbol menu lists the symbols a drawing's text most often wants, and **More Symbols...** opens a dialog
//! of six sets (Common, Currency, Arrows, Math, Greek, Shapes), a grid of characters with the one chosen shown larger with its code point, and **Insert** and **Close**. A double-click on a
//! character inserts it. **The sets hold only what the bundled faces draw** (the grid is set in the monospace family, Hack with Ubuntu Light behind it, which has the arrows, the math
//! signs and the geometric shapes the proportional face lacks; a test of the sets holds each character to it), so no character is a box in the dialog.
//!
//! **Where it goes**: with a text box open, the characters selected in the box are replaced (the caret is where the symbol goes), and the box opens again after it; with one shape selected and
//! no box, at the end of its text. The engine's `text.insert` makes the edit (one undo step, "Insert text"), and `shape.set_text` with a range when characters are selected. The window
//! commands are `window.symbols {close?}` (the dialog) and `window.symbol {text}` (a symbol at once, as a menu row does).

use diacraft_engine::{EngineError, Result};
use egui::{Context, CornerRadius, Id, Key, Modifiers, RichText, Sense, Stroke, StrokeKind, vec2};
use serde_json::{Value, json};
use crate::insert_links::{heading, list_row};
use crate::theme::{self, Tokens, size};
pub struct SymbolDialog {
fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.into() }
        let (mut insert, mut close) = (false, false);
                    heading(ui, &t, "Set");
                        if list_row(ui, &t, name, at == dialog.set, format!("symbol.set.{}", name.to_lowercase()), &mut seen) && at != dialog.set {
                    heading(ui, &t, "Characters");
                    Some(c) => {
                        ui.label(RichText::new(format!("{c}  U+{:04X}", c as u32)).font(egui::FontId::monospace(size::LABEL + 3.0)).color(t.text))
                    }
                crate::widgets::dialog_help(ui, "symbol", None);
                    let b =
                        ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                        if is_insert { insert = true } else { close = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            close = true;
        }
        self.ui.insert.symbol = Some(dialog);
        if close {
            self.close_symbols();
        } else if insert {
            self.apply_symbol();
        }
    }
}

#[cfg(test)]
mod tests {
}
