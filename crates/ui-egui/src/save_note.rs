//! The save note in the window: what a save across the VSDX and OpenDocument formats tells the person about the data the file carries (the native-format design's
//! 5.6, `docs/diacraft-format.md` 7.7).
//!
//! **The words are the engine's.** A save result has a `carried` field (`{classes, document_level, macros, objects, signatures_stale}`, never a warning), and
//! [`diacraft_engine::across::words`] says it: the design's text, exactly, one string for each part that applies (the carried data, the macro project and objects, the signatures),
//! in the design's order. The window keeps no copy of the words and never reads a warning: it reads the field with `Carried::from_json`, asks which format the file written is
//! (the engine's answer for the working file, [`diacraft_engine::file::OpenFile::format`]), and shows what `words` gives. With nothing to say there is no note, and a file written
//! as `.diacraft` has none to say (it holds the whole model).
//!
//! **Where it shows, and why.** The specifications describe one way a reference application treats a save that loses something: the Compatibility Checker, a dialog that comes
//! **before** a save into an earlier version's type, lists what the type cannot hold, and offers Continue or Cancel. It does not fit this note, for
//! three reasons. Nothing is lost: what the type has no place for is kept inside the file and read back, and the note says that other programs may leave it out, which is a warning about
//! later and not a loss now. The engine knows what a save carries only from the save (the result's `carried`; no command asks it beforehand), so a gate before the save would have to
//! write the file to ask. And a command never opens a dialog, so a program that runs the same `file.save_as` must get its answer in the result, not in a question. So the note is **a
//! card over the drawing, which the person reads in full and dismisses, and which never blocks the save**: the file is written, the status bar says so, and the card tells what the file
//! carries, in the room the drawing area has (it scrolls when the window is too short for it). It is no modal, so the window keeps taking keys and the pointer. The one question the window
//! does ask, because the engine refuses the save until it is answered, is the macro project that the type chosen cannot hold (`ask.rs`).
//!
//! **The check after the save**. A save through a model writer is read back by the engine and compared with the drawing, class by class, and the result is the save
//! result's `checked` field. **The card says it after the note's sentences**, in the engine's words (`diacraft_engine::check::words`): a heading, a line for each class that differs with its count, the
//! group "written as values the file format holds", or, for a check that could not finish, "the file was written; DiaCraft could not check it" and why. A card made of the check alone is the card of a
//! `.diacraft` file written from a drawing of another format. The Compatibility Checker before a save (Continue or Cancel) is still 0.3's: this reads the file after.
//!
//! **draw.io diagrams** (M-OUT-WARN). A write of a diagram answers a `written` field, and the card shows the
//! engine's sentences for it ([`diacraft_engine::drawiofile::written::words`]), the first always. It is shown after every such write, a Save and an Export among them, named after the file written.
//! An export of a picture leaves the card of a save as it is. A write of an Excalidraw scene, alone or inside a picture, answers the same field and has the same card.
//!
//! **Once for each save.** A save that carries something sets the note, replacing the last; a save that carries nothing takes the last away; another drawing (a New, an Open) takes it
//! away. A frame draws the card that is there and adds none. The ODF decision-8 note (what a LibreOffice save would drop, once in a session, in the banner: `save.rs`) is the engine's `notes`
//! and stays as it was; the card is drawn under the banner when both are up.
use crate::theme::{self, Tokens, size};
use crate::widgets;

#[cfg(test)]
mod tests {
        for odd in
            [json!(3), json!({ "done": true }), json!({ "done": true, "classes": [{ "class": "no such class", "count": 1 }], "as_values": false })]
}
