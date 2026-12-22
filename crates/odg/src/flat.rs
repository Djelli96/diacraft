//! `office:font-face-decls`, `office:styles`, `office:automatic-styles`, `office:master-styles`, `office:body`. This module tells a flat file
//! from a package by its first bytes ([`Form::of`]) and a flat drawing by its root ([`head`]), and names the eight children ([`Child`]).
//! The reader (`read/flat.rs`) and the writer (`write/flat.rs`) are built on it.
//!
//! **Telling one by its first bytes**. After an optional UTF-8 byte-order mark, white space, an XML declaration, comments and
//! processing instructions, the first start tag must begin and end within the first 64 KiB ([`HEAD_BYTES`]) and name `document` in the office
//! namespace by its URI, whatever its prefix (the namespace may be declared on that very tag). A DOCTYPE before it, a file in UTF-16, or no such
//! tag gives nothing. The scan looks at no byte past 64 KiB, so what it costs does not depend on the file.
use crate::Variant;
use crate::ns::OFFICE;
use crate::package::{DRAWING_MEDIA_TYPE, TEMPLATE_MEDIA_TYPE, unescape};
    /// All eight, in the order.
    #[cfg(test)]
    pub(crate) const ALL: [Child; 8] =

    /// The local name.
    #[cfg(test)]
    pub(crate) fn local(self) -> &'static str {
mod tests {
    use super::*;

    const O: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";

    fn doc(root: &str) -> String {
        let root = |attrs: &str| {
            head(format!("<office:document xmlns:office=\"{O}\" xmlns:x=\"urn:x\"{attrs}></office:document>").as_bytes()).expect("a root")
        };
}
