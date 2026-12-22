//! The package of a drawing made in code, the one the model writer starts from (ODF design decision 10).
//!
//! The `odg` crate writes by splicing an edit into a package that is already there, so a drawing that has no file yet needs one to start from: this is it. It is
//! the smallest package the specs describe for a drawing: `mimetype` first and stored, `content.xml` with one page, `styles.xml` with the page's layout, the five layers
//! and the master page the page names, `meta.xml` with the generator, `settings.xml` whose root holds nothing, and the manifest, whose rows are in the order R11 gives. Every
//! XML part says `office:version="1.4"`. It is written by hand from the OASIS ODF standard, and holds **no data of LibreOffice's**: the names are the five layers'
//! and the master page's `Default`, which interoperation needs, and nothing else of its styles. **No clock is read**: the same layout gives the same
//! bytes each time.
//!
//! [`compose_base`] makes the package of a layout. The model writer ([`crate::write_with`] with no original, `write/model/`) makes its own from the same parts
//! ([`parts`]): it puts the document's `meta.xml`, `settings.xml`, manifest rows and package entries in place of the default ones, and splices the pages and the shapes of the
//! model into the result as it splices an edit into a file.
//!
//! What the package holds of the page is what ODF can say of it: the size, the margins (none) and the way it is held. A theme, the list of stencils a template opens and
//! the snap options are DiaCraft's data, which `.odg` has no place for here (tier 2 and tier 3, `ext/`); they are not in the package, and the document read from it has none of
//! them.
//!
//! Harvested from `crates/engine/src/template/otg.rs` of the shelved branch of this repository (`compose`, which made the package of a template); see
//! `docs/provenance.md`.
use crate::package::{MANIFEST_PATH, MIMETYPE_PATH};
/// The namespace declarations of a part's root: the ones the part uses and no more (ODF Part 3, §1.5).
pub(crate) const NS_OFFICE: &str = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0""#;
const NS_STYLE: &str = r#"xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0""#;
const NS_DRAW: &str = r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0""#;
const NS_FO: &str = r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0""#;
const NS_SVG: &str = r#"xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0""#;
const NS_TEXT: &str = r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0""#;
pub(crate) const NS_META: &str = r#"xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0""#;
pub(crate) const NS_MANIFEST: &str = r#"xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0""#;


pub struct BaseLayout {
pub(crate) fn xml(namespaces: &[&str], root: &str, body: &str) -> String {
        &[NS_OFFICE, NS_STYLE, NS_TEXT, NS_DRAW, NS_FO, NS_SVG],
        &[NS_OFFICE, NS_STYLE, NS_TEXT, NS_DRAW, NS_FO, NS_SVG],
             <style:page-layout-properties fo:margin-top=\"0in\" fo:margin-bottom=\"0in\" fo:margin-left=\"0in\" fo:margin-right=\"0in\" \
    xml(&[NS_OFFICE, NS_META], "office:document-meta", &format!("<office:meta><meta:generator>{GENERATOR}</meta:generator></office:meta>"))
}

/// The default settings: **a root that holds nothing**. The ODF 1.4 schema has no empty `office:settings` (it holds one set of items or more), so the `<office:settings/>`
/// this part held was one the schema refuses (the `settings.xml` of 34 visits of files that had none), and a root with no child is one it takes; counts such a
/// part as none in the content check. It is written as the model writer writes the tree a read of it gives back (an empty element closed in its tag), so that the second save of a drawing that
/// held no settings is the first's bytes.
fn settings() -> String {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document-settings {NS_OFFICE} office:version=\"{VERSION}\"/>\n")
    let mut out = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<manifest:manifest {NS_MANIFEST} manifest:version=\"{VERSION}\">\n");
pub fn compose_base(layout: &BaseLayout) -> Result<Vec<u8>, WriteError> {
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        BaseLayout { variant: Variant::Template, width: 11.0, height: 8.5, landscape: true, stated: true }
            let rows: Vec<(&str, Option<&str>)> =
                package.manifest().entries.iter().map(|e| (e.full_path.as_str(), e.media_type.as_deref())).collect();
}
