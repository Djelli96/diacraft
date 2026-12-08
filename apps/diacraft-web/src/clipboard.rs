//! What the browser version decides about its clipboard without a browser:
//! the browser's types of a copy's formats, the copy's mark, the order a paste reads in, and which
//! clipboard a paste reads. `web_clipboard` (`wasm32` only) is the page's side, which meets the browser; the tests run this on the desktop.
//!
//! **A copy** (ours) is the window's item (`diacraft_ui_egui::system_clipboard::copy_item`, the same as the desktop's on X11 and Wayland)
//! in the browser's types: the shapes as the web custom format `web application/x-diacraft-shapes`, then SVG, PNG and HTML. **A copy that holds shapes
//! offers no plain text** (owner ruling, 2026-11-29): its labels travel in the HTML and in DiaCraft's own format, and plain text is
//! offered only when the copy is text, as from a text box being edited. The map and the numbered format a desktop writes for a page are the browser's own
//! business here, and are left out. Inside the copy or cut event the page sets the event's HTML, which every browser takes, even over plain HTTP; in the same
//! user action it writes one item of every type the browser says it supports ([`plan`]), which takes the place of the event's when the browser lets it.
//! **The HTML carries a mark of the copy**
//! (`data-diacraft-copy`, [`mark_html`]), so that a paste in the same page knows its own copy without reading the clipboard again, and a browser with no
//! custom formats (Safari) still pastes the shapes in the page that copied them.
//!
//! **A paste** (ours) takes DiaCraft's shapes first, then what PASTEIN's order takes (`diacraft_ui_egui::system_clipboard::OfferRead` over
//! the browser's MIME names: SVG, PNG and the other pictures, HTML, rich text, plain text), each within its cap. The browser's paste event (Ctrl+V or
//! Command+V) gives its data with no question: plain text, HTML and pictures as files, never a custom format. So a paste event ([`resolve`]): (1) holding
//! this page's own copy by its mark, while the window still holds that copy, pastes the window's copy; (2) holding another copy's mark (another page of
//! DiaCraft), nothing the page can read, or met while the browser already lets the page read its clipboard, reads the custom format through the
//! asynchronous Clipboard API (where Firefox and Safari may ask the person first) and takes the event's data when that gives no shapes, is refused or is
//! not there; (3) anything else is the event's data. **Paste from the ribbon or a menu** has no event: it reads the clipboard through the asynchronous API
//! alone, and a refusal is said in words. One paste reads one clipboard: the event's data and the asynchronous read are never both pasted.
//!
//! **What another page put there is another page's**: a web custom format of another type is left out ([`listed`]), a type the page cannot read
//! by itself (a list of files by their paths) too, and every load is capped before it is copied into the program.

use std::future::Future;
use std::sync::Arc;

use diacraft_clipboard::{ClipboardError, CustomFormat, Format, Item, Written};
use diacraft_engine::native_fragment;
use diacraft_ui_egui::system_clipboard::{OfferRead, Platform, ShapesOffer, Want, shapes_format};
use web_time::Instant;

/// The browser's type of DiaCraft's shapes: a web custom format of the shapes' MIME type.
pub const SHAPES_TYPE: &str = "web application/x-diacraft-shapes";

/// The attribute of the copy's HTML that holds its mark.
pub const MARK_ATTRIBUTE: &str = "data-diacraft-copy";

/// The types every browser that writes items takes: a browser that cannot say what it supports is taken to support these.
pub const SURE_TYPES: [&str; 3] = ["text/plain", "text/html", "image/png"];

/// How far into a pasted HTML the mark is looked for: the copy puts it at the start of its fragment.
pub const MARK_SCAN: usize = 8 * 1024;

/// The most types of one clipboard that are looked at.
pub const MAX_TYPES: usize = 64;

/// The most steps of a read: the steps of [`OfferRead`] end of themselves, and the bound keeps a mistake from spinning.
const MAX_STEPS: usize = 64;

/// The HTML format of a copy, as the window's pictures name it.
fn html_format() -> Option<Format> {
    CustomFormat::new("HTML Format", "public.html", "text/html").ok().map(Format::Custom)
}

/// The browser's type of an item's format: `None` for a format the browser has no type for (Windows' bitmaps and metafile handle, a list of files) and for the map and the
/// numbered format a desktop writes for a page's custom format, which the browser makes itself.
pub fn browser_type(format: &Format) -> Option<String> {
    match format {
        Format::Text => Some("text/plain".to_owned()),
        Format::Png => Some("image/png".to_owned()),
        Format::Custom(custom) if custom.mime() == native_fragment::MIME_NAME => Some(SHAPES_TYPE.to_owned()),
        Format::Custom(custom) if custom.mime().starts_with("application/web;") => None,
        Format::Custom(custom) => Some(custom.mime().to_owned()),
        Format::DibV5 | Format::Dib | Format::Emf | Format::FileList => None,
    }
}

/// The names a paste's read looks at, of the types a clipboard lists: DiaCraft's custom format under the shapes' MIME type; another custom format, the
/// marker of files, and the types of files by their paths (which a page cannot open) left out. At most [`MAX_TYPES`], each once.
pub fn listed(types: &[String]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for kind in types.iter().take(MAX_TYPES) {
        let name = if kind == SHAPES_TYPE {
            native_fragment::MIME_NAME
        } else if kind.starts_with("web ")
            || kind == "Files"
            || kind == "text/uri-list"
            || kind == "x-special/gnome-copied-files"
            || kind.starts_with("application/x-moz")
        {
            continue;
        } else {
            kind.as_str()
        };
        if !names.iter().any(|held| held == name) {
            names.push(name.to_owned());
        }
    }
    names
}

/// The mark of a copy as the HTML holds it.
fn mark_text(mark: u64) -> String {
    format!(" {MARK_ATTRIBUTE}=\"{mark:016x}\"")
}

/// `html` with `mark` on the first `div` of its fragment (the window's HTML has one, `system_clipboard/picture.rs`), else on its first `div`; as it is
/// when it has none.
pub fn mark_html(html: &str, mark: u64) -> String {
    const FRAGMENT: &str = "<!--StartFragment--><div";
    let at = html.find(FRAGMENT).map(|at| at + FRAGMENT.len()).or_else(|| html.find("<div").map(|at| at + "<div".len()));
    match at.and_then(|at| Some((html.get(..at)?, html.get(at..)?))) {
        Some((before, after)) => format!("{before}{}{after}", mark_text(mark)),
        None => html.to_owned(),
    }
}

/// The HTML of a copy that has none (no picture and no label): its mark alone, so that the shapes still travel with one.
pub fn marked_empty_html(mark: u64) -> String {
    format!(
        "<html><head><meta http-equiv=\"content-type\" content=\"text/html; charset=utf-8\"></head><body>\n<!--StartFragment--><div{}></div><!--EndFragment-->\n</body></html>\n",
        mark_text(mark)
    )
}

/// The mark of a copy in the first [`MARK_SCAN`] bytes of `html`: sixteen hexadecimal digits in [`MARK_ATTRIBUTE`]. `None` for none, or one written
/// otherwise.
pub fn mark_of(html: &str) -> Option<u64> {
    let end = (0..=html.len().min(MARK_SCAN)).rev().find(|at| html.is_char_boundary(*at))?;
    let head = html.get(..end)?;
    let opening = format!("{MARK_ATTRIBUTE}=\"");
    let start = head.find(&opening)? + opening.len();
    let digits = head.get(start..start.checked_add(16)?)?;
    if head.get(start + 16..start + 17) != Some("\"") || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u64::from_str_radix(digits, 16).ok()
}

/// One part of the item a copy writes through the asynchronous API.
#[derive(Clone, Debug)]
pub struct Part {
    /// The item's format it is.
    pub format: Format,
    /// The key in the browser's item: a MIME type, or `web ` and one.
    pub key: String,
    /// The type of its blob: the key without `web `.
    pub blob_type: String,
    pub bytes: Arc<[u8]>,
}

/// What a copy writes: the event's text and HTML, and the item of the asynchronous API.
#[derive(Clone, Debug, Default)]
pub struct WritePlan {
    /// The event's plain text: the copy's text, only when the copy is text (never with shapes).
    pub text: Option<String>,
    /// The event's HTML, marked.
    pub html: Option<String>,
    /// The parts of the item, in the order of the window's item.
    pub parts: Vec<Part>,
    /// The formats the event's data stands for: the text, the HTML, and the shapes by the HTML's mark.
    event_formats: Vec<Format>,
    /// The formats that could not be made, with why.
    pub left_out: Vec<(Format, ClipboardError)>,
    /// The formats of the window's item, in its order.
    order: Vec<Format>,
}

/// The plan of a copy of `item` with `mark`: each format made by `deadline` (a picture is made when it is asked for), in the browser's types; a part of
/// the asynchronous item only where `supports` says the browser takes its type.
pub fn plan(item: &mut Item, mark: u64, supports: &dyn Fn(&str) -> bool, deadline: Instant) -> WritePlan {
    let mut plan = WritePlan { order: item.formats(), ..WritePlan::default() };
    let shapes = shapes_format();
    // A copy that holds shapes offers no plain text (owner ruling): its labels travel in the HTML and in DiaCraft's own format. Only a
    // copy that is text, such as one from a text box being edited, offers the text.
    let carries_shapes = shapes.as_ref().is_some_and(|shapes| plan.order.contains(shapes));
    for format in item.formats() {
        if carries_shapes && format == Format::Text {
            continue;
        }
        let Some(kind) = browser_type(&format) else { continue };
        let bytes = match item.fetch(&format, deadline) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => continue,
            Err(why) => {
                plan.left_out.push((format, why));
                continue;
            }
        };
        let bytes = match kind.as_str() {
            "text/plain" => {
                let Ok(text) = std::str::from_utf8(&bytes) else { continue };
                plan.text = Some(text.to_owned());
                plan.event_formats.push(format.clone());
                bytes
            }
            "text/html" => {
                let Ok(html) = std::str::from_utf8(&bytes) else { continue };
                let marked = mark_html(html, mark);
                let bytes: Arc<[u8]> = Arc::from(marked.as_bytes());
                plan.html = Some(marked);
                plan.event_formats.push(format.clone());
                bytes
            }
            _ => bytes,
        };
        if supports(&kind) {
            let blob_type = kind.strip_prefix("web ").unwrap_or(&kind).to_owned();
            plan.parts.push(Part { format, key: kind, blob_type, bytes });
        }
    }
    if carries_shapes
        && plan.html.is_none()
        && let Some(format) = html_format()
    {
        let html = marked_empty_html(mark);
        if supports("text/html") {
            plan.parts.push(Part {
                format: format.clone(),
                key: "text/html".to_owned(),
                blob_type: "text/html".to_owned(),
                bytes: Arc::from(html.as_bytes()),
            });
        }
        plan.html = Some(html);
        plan.event_formats.push(format.clone());
        plan.order.push(format);
    }
    if carries_shapes
        && plan.html.as_deref().is_some_and(|html| mark_of(html) == Some(mark))
        && let Some(shapes) = shapes
    {
        plan.event_formats.push(shapes);
    }
    plan
}

impl WritePlan {
    /// What is on the clipboard: `event`, the event's data was set; `written`, how the asynchronous write ended, `None` when none was made. The shapes are
    /// offered when the custom format was written, or when the HTML that was written carries their mark (they then paste in this page only). A part the
    /// asynchronous write did not put there is left out with why; one the browser does not take was never offered and is not said.
    pub fn outcome(&self, event: bool, written: Option<&Result<(), String>>) -> Result<Written, String> {
        let mut there: Vec<&Format> = Vec::new();
        if event {
            there.extend(&self.event_formats);
        }
        let mut left_out = self.left_out.clone();
        match written {
            Some(Ok(())) => {
                there.extend(self.parts.iter().map(|part| &part.format));
                // The item takes the event's place: the shapes' mark is in its HTML too.
                if self.parts.iter().any(|part| part.key == "text/html") {
                    there.extend(self.event_formats.iter().filter(|f| shapes_format().as_ref() == Some(*f)));
                }
            }
            Some(Err(why)) => {
                for part in &self.parts {
                    if !there.contains(&&part.format) {
                        left_out.push((part.format.clone(), ClipboardError::Failed(why.clone())));
                    }
                }
            }
            None => {}
        }
        let offered: Vec<Format> = self.order.iter().filter(|format| there.contains(format)).cloned().collect();
        if offered.is_empty() {
            return Err(match written {
                Some(Err(why)) => why.clone(),
                _ => "the browser gave the page no clipboard to write to".to_owned(),
            });
        }
        Ok(Written { offered, left_out })
    }
}

/// What a read needs next, in the browser's types.
#[derive(Debug)]
pub enum Need {
    /// Whether the clipboard holds this page's own copy: [`Reading::owns`].
    Owns,
    /// The types it holds: [`Reading::types`].
    Types,
    /// The data of this type, at most this many bytes: [`Reading::loaded`].
    Load { kind: String, cap: usize },
    /// Nothing: this is what it holds.
    Done(ShapesOffer),
}

/// A read of a browser's clipboard, one step at a time: the desktop's read ([`OfferRead`]) over the browser's MIME names, so that a paste in the browser
/// takes what a paste on the desktop takes, in the same order and within the same caps.
#[derive(Debug)]
pub struct Reading {
    read: OfferRead,
}

impl Reading {
    /// A read; `trust_own`: the window holds the copy it last put there, so that finding its mark is enough.
    pub fn new(trust_own: bool) -> Reading {
        Reading { read: OfferRead::on(Platform::Unix, trust_own) }
    }

    pub fn need(&mut self) -> Need {
        for _ in 0..MAX_STEPS {
            match self.read.want() {
                Want::Owns => return Need::Owns,
                Want::Types => return Need::Types,
                // A browser keeps no count of changes: the types listed are compared instead.
                Want::Generation => self.read.generation(None),
                Want::Load(format, cap) => match browser_type(&format) {
                    Some(kind) => return Need::Load { kind, cap },
                    None => self.read.loaded(Ok(None)),
                },
                Want::Done(offer) => return Need::Done(offer),
            }
        }
        Need::Done(ShapesOffer::Unreadable("the read did not end".to_owned()))
    }

    pub fn owns(&mut self, own: bool) {
        self.read.owns(Ok(own));
    }

    pub fn types(&mut self, types: &[String]) {
        self.read.types(Ok(listed(types)));
    }

    pub fn loaded(&mut self, answer: Result<Option<Vec<u8>>, ClipboardError>) {
        self.read.loaded(answer);
    }
}

/// What a paste reads from: the paste event's data, or an item of the asynchronous API.
pub trait Source {
    /// The types it holds, as the browser lists them (files by their own types).
    fn types(&self) -> Vec<String>;
    /// The data of `kind`, refused past `cap` bytes before it is copied; `None` when it holds no such type.
    fn load(&self, kind: &str, cap: usize) -> impl Future<Output = Result<Option<Vec<u8>>, ClipboardError>>;
    /// The mark of the copy its HTML carries.
    fn mark(&self) -> impl Future<Output = Option<u64>>;
}

/// The browser's asynchronous clipboard, as a paste reads it.
pub trait AsyncClipboard {
    type Item: Source;
    /// Whether the page may ask for it at all: a secure page in a browser that has `navigator.clipboard.read`.
    fn can_read(&self) -> bool;
    /// Whether the browser lets the page read it now without asking the person.
    fn read_granted(&self) -> impl Future<Output = bool>;
    /// Its first item, `None` when it holds none; refused, in the browser's words.
    fn read(&self) -> impl Future<Output = Result<Option<Self::Item>, String>>;
}

/// Why a paste could not read the clipboard, in words for the person.
pub fn refused(why: &str) -> String {
    format!("the browser did not let DiaCraft read it ({why}); the keyboard's Paste (Ctrl+V or Command+V) pastes without asking")
}

/// Reads `source` in the order of a paste ([`Reading`]).
pub async fn drive<S: Source>(source: &S, trust_own: bool, own: Option<u64>) -> ShapesOffer {
    let mut read = Reading::new(trust_own);
    for _ in 0..MAX_STEPS {
        match read.need() {
            Need::Owns => {
                let own = own.is_some() && source.mark().await == own;
                read.owns(own);
            }
            Need::Types => read.types(&source.types()),
            Need::Load { kind, cap } => read.loaded(source.load(&kind, cap).await),
            Need::Done(offer) => return offer,
        }
    }
    ShapesOffer::Unreadable("the read did not end".to_owned())
}

/// Whether `types` holds DiaCraft's shapes.
fn holds_shapes(types: &[String]) -> bool {
    types.iter().any(|kind| kind == SHAPES_TYPE)
}

/// What a paste takes: from `event`, the data of the browser's paste event, when it raised one; else from the asynchronous clipboard
/// alone. `trust_own`: the window holds the copy it last put there; `own`: that copy's mark.
pub async fn resolve<C: AsyncClipboard, S: Source>(clipboard: &C, event: Option<&S>, trust_own: bool, own: Option<u64>) -> ShapesOffer {
    let Some(event) = event else {
        if !clipboard.can_read() {
            return ShapesOffer::Unavailable;
        }
        return match clipboard.read().await {
            Ok(Some(item)) => drive(&item, trust_own, own).await,
            Ok(None) => ShapesOffer::Empty,
            Err(why) => ShapesOffer::Unreadable(refused(&why)),
        };
    };
    let mark = event.mark().await;
    if trust_own && own.is_some() && mark == own {
        return ShapesOffer::Own;
    }
    let empty = listed(&event.types()).is_empty();
    let ask = clipboard.can_read() && (mark.is_some() || empty || clipboard.read_granted().await);
    if ask {
        match clipboard.read().await {
            Ok(Some(item)) if empty || holds_shapes(&item.types()) => return drive(&item, trust_own, own).await,
            Ok(None) if empty => return ShapesOffer::Empty,
            Err(why) if empty => return ShapesOffer::Unreadable(refused(&why)),
            // No shapes there, or a refusal: the event's data is what was pasted.
            Ok(_) | Err(_) => {}
        }
    }
    drive(event, trust_own, own).await
}
