
pub(crate) mod bitmap;
mod drawio;
mod files;
mod first_page;
mod html;
pub use scene::{MAX_SCENE_BYTES, is_scene};
pub use svg::{PAGE_PICTURE_ATTRIBUTE, is_page_picture, mark_page_picture};


/// A picture to insert: its bytes as the drawing is to hold them, and what their header says.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub bytes: Arc<[u8]>,
    pub info: Info,
}

/// What a paste inserts.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    Picture(Picture),
    Text(Arc<str>),
    /// Shapes read from an SVG, in the shapes format of the clipboard, pasted as a copy of another drawing's.
    Shapes(Arc<[u8]>),
    Files(FileSet),
}

/// What was read of another program's data, for `edit.paste_external`.
#[derive(Clone, Debug, PartialEq)]
pub struct External {
    pub content: Content,
    /// What was left out or changed, in words.
    pub notes: Vec<String>,
}

/// What a read of one format gave.
#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    Content(Box<External>),
    /// Nothing to paste in it, and why when there is something to say.
    Nothing(Option<String>),
    /// It cannot be pasted in the form a paste makes of this kind (an SVG with content that has no editable form): the next format is tried, and these words,
    /// which hold none of the data, are said when none is pasted.
    Skipped(String),
}

// A size is never NaN: it is worked out from whole numbers.
impl Eq for External {}

/// Reads `bytes`, one format of `kind`, within its budgets. An `Err` is a refusal, in words that hold none of the data.
pub fn read(kind: Kind, bytes: &[u8]) -> Result<Read, String> {
    if let Some(done) = settled(kind, bytes)? {
        return Ok(done);
    }
    match kind {
        Kind::Svg => svg::read(bytes),
        Kind::Emf | Kind::Wmf | Kind::Png | Kind::Bmp | Kind::Jpeg | Kind::Gif => bitmap::as_is(kind, bytes),
        Kind::Dib => bitmap::dib(bytes),
        Kind::Tiff => bitmap::tiff(bytes),
        Kind::CfHtml => html::cf_html(bytes),
        Kind::Html => html::document(bytes),
        Kind::Rtf => rtf::read(bytes),
        Kind::Text => text::read(bytes),
        Kind::DropFiles => files::drop_files(bytes),
        Kind::UriList => files::uri_list(bytes),
    }
}

/// [`read`] of the text of a clipboard for a person who chose the text itself (Paste Special): a diagram is still its shapes, and a scene and a Mermaid flowchart are
/// the words they are.
pub fn read_words(bytes: &[u8]) -> Result<Read, String> {
    match settled(Kind::Text, bytes)? {
        Some(done) => Ok(done),
        None => text::read_words(bytes),
    }
}

/// What no reader is asked about: bytes past the cap of their kind, refused, and no bytes, nothing to paste.
fn settled(kind: Kind, bytes: &[u8]) -> Result<Option<Read>, String> {
    if bytes.len() > kind.cap() {
        return Err(format!("the {} is larger than the {} MiB a paste takes", kind.word(), kind.cap() / (1024 * 1024)));
    }
    Ok(bytes.is_empty().then_some(Read::Nothing(None)))
}

/// A read that gave content, with no note.
fn content(content: Content) -> Read {
    Read::Content(Box::new(External { content, notes: Vec::new() }))
}
