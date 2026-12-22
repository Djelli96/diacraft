//! Data another program put on the system clipboard, read and checked.
//!
//! A window hands [`read`] the bytes of one format, with its [`Kind`]; [`read`] gives what a paste inserts ([`External`]), or says that this format holds
//! nothing to paste, or refuses it in words. It runs on the clipboard's own thread, never on a window's: pictures are decoded and re-encoded there and files
//! are read there. The insertion is `edit.paste_external` (`draw/external.rs`): one undo step, nothing of it on a refusal.
//!
//! Our rule. *What each kind becomes.* SVG: editable shapes ([`svg`]). Diagram XML as text or in HTML: editable shapes ([`drawio`]). A scene's JSON as text or in HTML: editable shapes ([`scene`]). A Mermaid flowchart as text or in HTML: editable shapes ([`mermaid`]). EMF, WMF, PNG, JPEG, BMP and GIF: a picture of the bytes as they are (a GIF is held and drawn as a placeholder). A
//! device-independent bitmap and a TIFF: a picture of a PNG made from their pixels, so that it is drawn (a TIFF this cannot decode is kept as it is and shown
//! as a placeholder). HTML: the first picture inside it (a `data:` address in base64), else its text as it reads ([`html`]). RTF and plain
//! text: a text box of their text. Files: the pictures among them, each as Insert, Pictures takes it; a drawing among them is named and offered, never opened by
//! a paste ([`files`]).
//!
//! Our rule. *Refusal.* A format that is broken, too large or past a budget is **refused**, and the paste ends there: a lower format is not
//! taken in its place, so that what is pasted is never silently less than what was copied. A format that holds nothing to paste (empty text, HTML with only a
//! link to a picture elsewhere) lets the next one be tried. **A format that cannot be pasted in the form a paste makes of it** (an SVG with content that has
//! no editable form, alone or inside HTML) is **passed over** ([`Read::Skipped`]): the next one is tried, and its words are said only when nothing is pasted
//! Nothing is fetched and nothing pasted is run.
//!
//! *Budgets* are per kind ([`Kind::cap`]); text is at most [`MAX_TEXT_CHARS`] characters, unless it is a diagram's XML ([`MAX_DRAWIO_BYTES`]) or a scene's JSON ([`MAX_SCENE_BYTES`]), or a Mermaid flowchart, whose reader has its own most; a picture at most [`MAX_PICTURE_BYTES`] and
//! [`MAX_PICTURE_PIXELS`]; at most [`MAX_FILES`] files and [`MAX_FILE_BYTES`] between the pictures read.

use std::sync::Arc;

use crate::draw::MAX_TEXT_CHARS;
use crate::draw::pictures::{Info, MAX_PICTURE_BYTES};
mod mermaid;
mod rtf;
mod scene;
mod svg;
mod text;

pub use drawio::{MAX_DRAWIO_BYTES, WORK_PER_BYTE};
pub use files::{FileSet, MAX_FILE_BYTES, MAX_FILES, MAX_LIST_BYTES, PastedFile, list_paths};
    /// Text with LF line ends, not empty, within [`MAX_TEXT_CHARS`].
