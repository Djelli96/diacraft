
use diacraft_container::zip::{ArchiveWriter, Method};

use crate::Variant;
/// The generator, as the splice writer writes it: the application and its version.
pub(crate) use crate::write::GENERATOR;
use crate::write::WriteError;

/// The name of the one page: the name a new drawing's first page has.
pub(crate) const PAGE_NAME: &str = "Page-1";

/// The master page the page names, and the layout the master page names.
pub(crate) const MASTER_PAGE: &str = "Default";
const LAYOUT: &str = "PM1";

/// The five layers every drawing's layer set names (names only).
pub(crate) const LAYERS: [&str; 5] = ["layout", "background", "backgroundobjects", "controls", "measurelines"];

/// The version every part says it is.
pub(crate) const VERSION: &str = "1.4";

/// The words of a refusal of a page whose size is not a length.
pub(crate) const NO_SIZE: &str =
    "a first page whose width and height are not both lengths above 0 (the package a drawing is written onto is made for that page's size)";

/// What the package is made for: its kind and the page it starts, the page's size in inches (the unit of the model's pages).
#[derive(Clone, Copy, Debug, PartialEq)]
    /// A drawing (`.odg`) or a drawing template (`.otg`): the media type `mimetype` and the manifest's root row state.
    pub variant: Variant,
    /// The page's width in inches.
    pub width: f64,
    /// The page's height in inches.
    pub height: f64,
    /// Whether the paper is held with its long side across (`style:print-orientation`).
    pub landscape: bool,
    /// Whether the layout says which way the paper is held. The reader gives the page a `PrintPageOrientation` cell from it, which the blank page a new drawing starts
    /// from has never had (its orientation is the size's), so the blank page's layout says none and a template's, which has always had the cell, does.
    pub stated: bool,
}

/// The five parts of the package of `layout`, as text.
pub(crate) struct Parts {
    pub content: String,
    pub styles: String,
    pub meta: String,
    pub settings: String,
    pub manifest: String,
}

/// A length as ODF writes it, in inches: the shortest decimal that reads back exactly. `None` for a size that is not a length (not finite or not above 0).
fn inches(length: f64) -> Option<String> {
    (length.is_finite() && length > 0.0).then(|| format!("{length}in"))
}

/// A part's text: the declaration, the root with its declarations and version, and `body`.
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{root} {} office:version=\"{VERSION}\">{body}</{root}>\n", namespaces.join(" "))
}

fn content() -> String {
    xml(
        "office:document-content",
        &format!(
            "<office:font-face-decls></office:font-face-decls><office:automatic-styles></office:automatic-styles>\
             <office:body><office:drawing><draw:page draw:name=\"{PAGE_NAME}\" draw:master-page-name=\"{MASTER_PAGE}\"></draw:page></office:drawing></office:body>"
        ),
    )
}

fn styles(layout: &BaseLayout) -> Option<String> {
    let (width, height) = (inches(layout.width)?, inches(layout.height)?);
    let orientation = match (layout.stated, layout.landscape) {
        (false, _) => String::new(),
        (true, true) => " style:print-orientation=\"landscape\"".to_owned(),
        (true, false) => " style:print-orientation=\"portrait\"".to_owned(),
    };
    let layers: String = LAYERS.iter().map(|name| format!("<draw:layer draw:name=\"{name}\"/>")).collect();
    Some(xml(
        "office:document-styles",
        &format!(
            "<office:font-face-decls></office:font-face-decls><office:styles></office:styles>\
             <office:automatic-styles><style:page-layout style:name=\"{LAYOUT}\">\
             fo:page-width=\"{width}\" fo:page-height=\"{height}\"{orientation}/></style:page-layout></office:automatic-styles>\
             <office:master-styles><draw:layer-set>{layers}</draw:layer-set><style:master-page style:name=\"{MASTER_PAGE}\" style:page-layout-name=\"{LAYOUT}\"/></office:master-styles>"
        ),
    ))
}

fn meta() -> String {
}

/// The manifest: the root row, then a row for each part in the order of R11. `mimetype` and the manifest itself are not listed.
fn manifest(variant: Variant) -> String {
    out.push_str(&format!(
        " <manifest:file-entry manifest:full-path=\"/\" manifest:version=\"{VERSION}\" manifest:media-type=\"{}\"/>\n",
        variant.media_type()
    ));
    for part in ["content.xml", "styles.xml", "meta.xml", "settings.xml"] {
        out.push_str(&format!(" <manifest:file-entry manifest:full-path=\"{part}\" manifest:media-type=\"text/xml\"/>\n"));
    }
    out.push_str("</manifest:manifest>\n");
    out
}

/// The parts of the package of `layout`: `Err` says in words why there are none (a page whose size is no length).
pub(crate) fn parts(layout: &BaseLayout) -> Result<Parts, WriteError> {
    let styles = styles(layout).ok_or(WriteError::Unsupported(NO_SIZE))?;
    Ok(Parts { content: content(), styles, meta: meta(), settings: settings(), manifest: manifest(layout.variant) })
}

/// The package of a drawing whose one page is as `layout` says: the bytes of an `.odg` or an `.otg`. `Err` says in words why there is none (a size that is no length, or an
/// archive the container's writer refused).
    let Parts { content, styles, meta, settings, manifest } = parts(layout)?;
    let mut archive = ArchiveWriter::new();
    // The media type first, stored, with no extra field.
    archive.add(MIMETYPE_PATH, layout.variant.media_type().as_bytes(), Method::Stored).map_err(WriteError::Package)?;
    for (name, text) in
        [("content.xml", &content), ("styles.xml", &styles), ("meta.xml", &meta), ("settings.xml", &settings), (MANIFEST_PATH, &manifest)]
    {
        archive.add(name, text.as_bytes(), Method::Deflated).map_err(WriteError::Package)?;
    }
    archive.finish().map_err(WriteError::Package)
}

#[cfg(test)]
