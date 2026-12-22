//! What the reader keeps of the package and of the document's own parts, as data in the model (the native-format design's §3.4 and §4.2): the font faces, `meta.xml`,
//! `settings.xml`, the roots of the parts, `mimetype`, the manifest's rows and the package entries no model field reads. A `.diacraft` file keeps no original, so **whatever the model
//! does not hold here is lost the day a drawing opened from an `.odg` is saved as one**. The model holds this data **as the file had it when it was read**: it follows the file
//! where a model writer needs it, by [`crate::read_package_data`] and [`crate::PackageData::put`] (`package_data.rs`), since a splice save writes some of it anew.
//!
//! # What goes where
//!
//! * **Font faces** (`Document.fonts`): one [`FaceName`] for each distinct `style:font-face` of the two parts' `office:font-face-decls`, in the order read (`styles.xml` first). Its `name_u`
//!   is the family the face names (`svg:font-family`, quotes taken off, which is what a run's font cell holds, so the engine's lookup by family finds it), or the declaration's
//!   `style:name` when it names no family. **The declaration is held exactly**, in the face's `odf` slot: every attribute, the namespace declarations among them, in order, and every child
//!   (`svg:font-face-src`). A declaration equal to one held, attribute for attribute and child for child, is the same face and is held once (a producer declares a face in both parts). At most
//!   [`MAX_FACES`], and the face past it refuses the drawing.
//! * **`meta.xml`**: `dc:title` is [`Document::title`]; the fields both formats say are [`DocProps`] (`dc:description`, `dc:subject`, the first `meta:keyword`, `meta:initial-creator` as the
//!   creator, `dc:creator` as the last modifier, `meta:creation-date`, `dc:date` as the modified time, `meta:print-date`, `dc:language`); each `meta:user-defined` is a
//!   [`CustomProp`] of [`Format::Odf`]; **everything else** (the generator, the statistics, the editing cycles, a second title, an element with attributes of its own, a comment) is
//!   kept whole in `OdfDoc.meta`, each node with the number of typed fields before it. A field is typed only while it is a plain text element with no attribute and the first of its name: the
//!   writer puts back what the model says and what is kept, so no byte of a field is lost. **A `meta.xml` that is not of that shape** (past the cap of a small part, an `office:meta` of
//!   attributes of its own, a root child that is not `office:meta`) is not read into fields at all: it is a package entry, kept as bytes ([`Part`]).
//! * **`settings.xml`**: the whole tree, `OdfDoc.settings`. One past the small-part cap is a package entry of bytes, as `meta.xml` is.
//! * **The roots**: the attributes (the namespace declarations among them) of the root of `content.xml`, `styles.xml`, `meta.xml`, `settings.xml` and the manifest, in `OdfDoc.roots` by
//!   the entry's name; `mimetype` is `OdfDoc.mimetype`.
//! * **The manifest's rows**: a row for an entry that is a [`Part`] is on the part (its media type, its other attributes); every other row (the root's, a row for `content.xml`, for a
//!   picture the model holds, for an entry the package lacks, a second row for one name, a row with no name, which is held under the empty name) is in `OdfDoc.manifest_rows`, by the
//!   name it gives, with all its attributes but that one.
//! * **The package entries**: every file and folder the model does not read as something else is a [`Part`] of [`Format::Odf`] in the order of the archive's directory, its bytes **shared with
//!   the package** (never a copy), its role by its name ([`role_of`]). What the model reads as something else, and so is no part: `mimetype`, the manifest, `content.xml`, `styles.xml`,
//!   `meta.xml` and `settings.xml` when they are read into fields, DiaCraft's own document file, and a picture a frame shows.
//!
//! # Cost
//!
//! Every value is **charged to the read's items before it is made** ([`charge`]), by the sizes of its own type and the bytes of its text, as the rest of the model's data is. The package
//! entries' bytes are charged to the media budget (`Limits::max_media_bytes`) twice over: once by the package, from the sizes its directory states, before the entry is inflated
//! ([`Package::read_kept`]), and again here as the part is made, so that an entry the package inflated for the reader's own sake (an oversize `meta.xml`) is charged too.
//! The work is counted in the reader's own units (`work.elements` and `work.attributes`: every node and attribute walked, to hash, to compare or to hold).

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::mem::size_of;
use diacraft_doc::{
    CustomProp, DocProps, Document, ExtData, FaceName, Format, Kept, MAX_PARTS, Part, PartRole, Passthrough, Placed, RawAttrs, RawElement, RawNode,
};

use super::cost::{held, priced, slot};
use super::names::{Names, Ns};
use super::shapes::{element_cost, raw_element};
use super::{ITEM_BYTES, Reader};
use crate::error::OdgError;
use crate::package::{MANIFEST_PATH, MIMETYPE_PATH, Package};
/// Items a user-defined property costs beside the bytes of its strings: the [`CustomProp`] in the document's list of them, which grows by doubling, and the three
/// allocations of its text, by the law of the memory tests a quarter above ([`super::cost::priced`]). It was the property and three counts (two items);
/// counted, a property kept 216 bytes in 3 allocations and was charged 3 items, where the law asks 315.
/// ([`super::cost::priced`]). It was three items; counted, an entry kept 253 bytes in 5 allocations and was charged 4 items and its bytes, where the law asks
/// 405.
    r.take_items(items.saturating_add(super::cost::text(bytes).div_ceil(ITEM_BYTES)))
/// The bit of the part a declaration is in, for [`Faces::parts`].
fn part_bit(file: super::styles::File) -> u8 {
    match file {
        super::styles::File::Styles => 1,
        super::styles::File::Content => 2,
    fn find(&self, hash: u64, el: &El) -> (Option<usize>, u64, u64) {
pub(crate) fn face<'t>(r: &mut Reader<'_>, names: &Names<'t>, el: &'t El, file: super::styles::File) -> Result<(), OdgError> {
// ---- meta.xml --------------------------------------------------------------------------------------------------------------------------
    title: Option<Arc<str>>,
    props: DocProps,
    kept: Passthrough,
}
enum Field {
    const COUNT: usize = 10;

    fn of(ns: Ns, local: &str) -> Option<Field> {
    fn slot(self) -> usize {
        self as usize
    }
}

/// The text of `el` when it is a plain text element: no attribute (a namespace declaration is one) and nothing but text in it.
fn plain_text(el: &El) -> Option<String> {
    if !el.attrs.is_empty() || el.children.iter().any(|n| !matches!(n, Node::Text(_) | Node::CData(_))) {
        return None;
    }
    Some(el.text())
}
    matches!(node, Node::Text(t) if t.chars().all(char::is_whitespace))
}

impl Meta {
    fn set(&mut self, field: Field, text: &str) {
/// Reads `meta.xml`'s tree into [`Meta`], or says it is not of the shape the fields can hold (`None`: the part is kept as bytes). The tree's root is `office:document-meta` (the caller
/// has read its generator, which refuses any other root). Each value is charged before it is made.
            // A comment, an instruction or text that is no layout: kept where it stood.
        let mut done = false;
        if let Some(field) = Field::of(ns, local)
            && let Some(slot) = seen.get_mut(field.slot())
            && !*slot
            && let Some(text) = plain_text(child).filter(|t| !t.is_empty())
        {
            done = true;
        } else if ns == Ns::Meta && local == "user-defined" && child.children.iter().all(|n| matches!(n, Node::Text(_) | Node::CData(_))) {
                typed = typed.saturating_add(1);
                names.leave(mark);
                continue;
            }
            if let Some((name_key, name)) = name {
                let rest: Vec<(String, String)> = child
                    .attrs
                    .iter()
                    .filter(|(k, _)| k != name_key && kind.is_none_or(|(key, _)| k != key))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                done = true;
            }
        }
        }
        names.leave(mark);
    }
    Ok(out)
/// Reads `settings.xml`'s tree whole, charged before it is made.
    roots: Vec<(Arc<str>, RawAttrs)>,
    let manifest = package.manifest();
    // The roots: the manifest's own, beside those of the parts the read parsed.
    // What the containers of the parts hold that no field reads: their attributes after the roots', and their children.
    std::mem::take(&mut r.unread).put(&mut ext.odf);
    // The entries, in the order of the directory, and the rows they take with them.
    // Every row no part took is held by the name it gives (a row with no name under the empty one).
    let ext = doc.ext.make_mut();
    for (row, taken) in manifest.entries.iter().zip(&consumed) {
    for part in parts {
        doc.parts.push(part);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    fn el(text: &str) -> El {
        match face(&mut r, &names, &tree, crate::read::styles::File::Styles) {
        assert_eq!(plain_text(&el("<a>x y</a>")).as_deref(), Some("x y"));
        assert_eq!(plain_text(&el("<a/>")).as_deref(), Some(""));
        assert_eq!(plain_text(&el("<a><![CDATA[c]]>d</a>")).as_deref(), Some("cd"));
        for not in [r#"<a k="v">x</a>"#, r#"<a xmlns:x="urn:x">x</a>"#, "<a>x<b/></a>", "<a><!--c-->x</a>"] {
            assert_eq!(plain_text(&el(not)), None, "{not}");
}
