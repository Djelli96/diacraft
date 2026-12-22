//! DiaCraft's data in VSDX files: keyed, stamped and judged (the native format's design, 5.1, 5.2 and 5.4).
//!
//! A drawing that holds data of the OpenDocument format (what the `.odg` reader keeps in the `odf` side of the slots, the parts and custom properties it tags as its own, and what a
//! newer `.diacraft` wrote that this build does not know) and is saved as a VSDX file **carries that data inside the file**, in DiaCraft's solution part, so that it comes back when
//! DiaCraft reads the file again. A VSDX program that does not know the part ignores it, and the file draws the same without it: **no cell is copied**, the cells are written natively
//! and the data beside them rides.
//!
//! **Items.** The part's `Data` element holds, besides DiaCraft's own settings (`Document::diacraft`), one `item` for the document's data and one for each page, master, style and shape
//! that has some. An item has the fragment of the model that holds its data (a shell: `shell.rs`) as its one element of the codec's vocabulary (`diacraft_sheetxml::model`), its
//! **key**, and its **stamp**:
//!
//! | `kind` | key | the fragment |
//! |---|---|---|
//! | `document` | none | the document part of the codec, with the slots, the faces and the sheet's places that hold something |
//! | `parts` | none | the document part of the codec, with the parts and the custom properties of the other formats: **no stamp**, since they sit beside nothing the file says |
//! | `page`, `master` | `id` | the page or master's part, with its slot, the slots of its sheet and its connects |
//! | `style` | `name`; `id` when it has none or another style has its name | the style |
//! | `data-source` | `id` (the data set's) | where the data set's rows came from, which the file's connection does not say whole; the stamp is of the connection's text |
//! | `shape` | `of` (the page's `id`) and `id` | the shape, without its children |
//! | `master-shape` | `of` (the master's `id`) and `id` | the same, in a master |
//!
//! A shape item also holds an `at` element for each text part that rides, with its place (`n`, the markers before it, and `k`, the bytes of characters since the last one).
//! The stamp is the item's `fp` attribute (`stamp.rs`): what the file says of the object **as VSDX says it**, at the time the item was written.
//!
//! **Bytes** (a macro project, an object, a fill image: anything the document's parts and definitions hold as bytes) are not in the part. Each distinct byte string is a package part of
//! DiaCraft's own, `/diacraft/blob<n>.<ext>`, with the media type for its content type, and a relationship of type [`BLOB_REL_TYPE`] from the solution part to it. The document item's
//! `blob` records (the codec's list: number, media type, size, stamp of the bytes) name the part by the **relationship's `Id`** in their `path`.
//!
//! **The judge** (`read.rs`; the design's 5.4, tier 3). A read keeps an item only while it is good:
//!
//! * **an item whose object is not in the file is dropped, silently**: another program took the page or shape away;
//! * **an item whose stamp no longer matches is dropped**: another program changed what the item sits beside, and its edit wins;
//! * an item that names a part the package does not have, and two blobs that name one part, are dropped **with a note**; so is an entry name that no `.odg` package could hold
//!   (`odf_entry_name_ok`: `..`, an absolute path, a name that reaches outside the package, one that differs from an earlier by case only);
//! * a part is **read only when its item is good, charged to the budget before it is copied, and never parsed, run or opened**: it is bytes (`a_macro_part_is_never_parsed`);
//! * an item that is damaged, or that the pool cannot afford, is left out **and said**: reading never fails the drawing for what the carrier holds.
//!
//! **Caps.** The solution part is read up to [`crate::MAX_SOLUTION_PART_BYTES`] (64 MiB). Each part of DiaCraft's is held to the package's cap for a part (256 MiB) and all of them to
//! the package's: 50,000 parts and 1 GiB. A save that would pass one is refused in words that name the part; nothing is cut.
//!
//! **A part of DiaCraft's is DiaCraft's** when the solution part holds nothing but the `Data` and its relationships are all of the type above: then the model rebuilds both, and the
//! parts they name are not held as parts of the package. Any other solution part (another program's content beside the `Data`) is patched and gets no items; the save says so.

mod read;
mod shell;
mod size;
mod stamp;
mod write;

use diacraft_opc::xml::El;

pub(crate) use self::read::{Item, known_items};
/// For the Kani harnesses of the crate (`crate::kani_proofs`).
#[cfg(kani)]
pub(crate) use self::write::too_large;
pub(crate) use self::write::{Built, PicturePlace, build, data_element, data_version, same};

/// The relationship type from the solution part to a part of DiaCraft's. A URI, as every relationship type is: DiaCraft's namespace and `:blob` (`diacraft_doc::DIACRAFT_URN`).
pub const BLOB_REL_TYPE: &str = "urn:app.diacraft:extension:blob";

/// The folder DiaCraft's parts are named in, with its slash.
pub(crate) const BLOB_DIR: &str = "/diacraft/";

/// The most parts of DiaCraft's own one file carries: **a relationships part is at most 4 MiB** (the package's cap for a part of its own kind), and a row of the solution part's, to a part named
/// `/diacraft/blob<n>.<ext>`, is about 130 bytes, so 30,000 rows are 3.9 MB. More is refused at the save, in words (`write.rs`), and a reader that finds more refuses the relationships part as any.
pub(crate) const MAX_CARRIED_PARTS: usize = 30_000;

/// The local name of an item.
pub(crate) const ITEM: &str = "item";

    /// The parts and custom properties of the other formats: bytes and fields that sit beside nothing the file says, so the item has no stamp (the design's 7.5: an item with no
/// The most bytes an entry name of the other format may have: the container's.
const MAX_ENTRY_NAME_BYTES: usize = diacraft_container::limits::MAX_PART_NAME_BYTES;

/// The entries an `.odg` package makes itself and a model never holds as parts, which a carried part may not take the name of (compared ASCII case-insensitively), and the folder of
/// DiaCraft's own entries there.
const ODF_RESERVED: [&str; 4] = ["mimetype", "content.xml", "styles.xml", "meta-inf/manifest.xml"];
const ODF_OWN_FOLDER: &str = "diacraft/";

/// The entries an `.odg` package makes itself from the model's fields **or takes whole from a part of the model of that name** (the `.odg` reader holds a `meta.xml` that is not
/// of the shape the fields hold, and a `settings.xml` past the cap of a small part, as parts of bytes, and the `.odg` model writer writes such a part in the place of the one it would make).
/// A carried part may have **exactly** such a name (a drawing read from an `.odg` holding one could not be saved as a VSDX file); another spelling of it is refused as a
/// reserved name is, since it would stand beside the part the writer makes and take its place where names are compared without case.
const ODF_STAND_INS: [&str; 2] = ["meta.xml", "settings.xml"];

/// Whether a part, by the name the package gives it (absolute, with its slash), may be one of DiaCraft's own: **under `/diacraft/`** (compared ASCII case-insensitively), not a folder and not a
/// relationships part. A relationship of the type of a part of DiaCraft's own that leads anywhere else (a page, a master, the document) is no part of DiaCraft's, whatever it says: the
/// reader never reads such a part as bytes the data names, and **a save never takes it out** (it is another part's, and is kept as the file has it).
pub(crate) fn is_blob_target(name: &str) -> bool {
    let folded = name.to_ascii_lowercase();
    folded.starts_with(BLOB_DIR) && folded.len() > BLOB_DIR.len() && !folded.ends_with('/') && !diacraft_opc::name::is_rels_part(&folded)
}

/// What a save wrote as real VSDX, and the carrier therefore leaves out (`write/objects.rs`): **the parts of the other format that went natively** as embeddings (their bytes are the
/// Whether `name` is an entry name an OpenDocument package may hold, and a part of the other format may carry: **the rules of the container that writes one** (a name with `..` as a
/// segment, a leading slash, a backslash or a drive letter reaches outside the package or is no name), with a segment never empty or a control character, and not the name of an
/// entry the package makes itself or of the folder of DiaCraft's own, but for the two parts the package takes from the model as they are ([`ODF_STAND_INS`], spelt exactly). A folder's
/// name ends in a slash. Used before a name is ever written into an `.odg`, and before a part is put in the model.
pub(crate) fn odf_entry_name_ok(name: &str) -> bool {
    let bare = name.strip_suffix('/').unwrap_or(name);
    let bytes = name.as_bytes();
    let drive = matches!((bytes.first(), bytes.get(1)), (Some(c), Some(b':')) if c.is_ascii_alphabetic());
    if bare.is_empty()
        || name.len() > MAX_ENTRY_NAME_BYTES
        || name.starts_with('/')
        || name.contains('\\')
        || drive
        || name.chars().any(|c| c.is_control())
        || bare.split('/').any(|segment| segment.is_empty() || segment == "." || segment == "..")
    {
        return false;
    }
    if ODF_STAND_INS.contains(&name) {
        return true;
    }
    let folded = bare.to_ascii_lowercase();
    !(ODF_RESERVED.contains(&folded.as_str())
        || ODF_STAND_INS.contains(&folded.as_str())
        || folded.starts_with(ODF_OWN_FOLDER)
        || folded == "diacraft")
}

/// What an entry of an `.odg` package is for, **by its name**: the rule of the `.odg` reader, which fills the role of the parts it keeps. A part that rides in a VSDX file
/// is given the role its name says when it is read, whatever the item that carries it declares: **a role in a file is a claim, and a name is what the entry is**.
pub(crate) fn odf_role_of(name: &str) -> diacraft_doc::PartRole {
    use diacraft_doc::PartRole;
    let object = name.strip_prefix("Object ").is_some_and(|rest| {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        digits > 0 && rest.get(digits..).is_some_and(|tail| tail.starts_with('/'))
    });
    if name.starts_with("Thumbnails/") && !name.ends_with('/') {
        PartRole::Thumbnail
    } else if odf_macro_name(name) && name != "META-INF/macrosignatures.xml" {
        PartRole::MacroProject
    } else if name == "META-INF/macrosignatures.xml" {
        PartRole::MacroSignature
    } else if name == "META-INF/documentsignatures.xml" {
        PartRole::Signature
    } else if name.starts_with("ObjectReplacements/") {
        PartRole::ObjectReplacement
    } else if object {
        PartRole::ObjectFile
    } else if name.starts_with("Fonts/") {
        PartRole::Font
    } else {
        PartRole::Other
    }
}

/// Whether an entry name is a macro project's of an `.odg` package: `Basic/` and `Scripts/` (and what is in them), and the macro signatures. **Compared ASCII case-insensitively**, so that a
/// name that differs in case only is not a way round the rule: a program that unzips on a case-folding file system sees the same entry.
pub(crate) fn odf_macro_name(name: &str) -> bool {
    let folded = name.to_ascii_lowercase();
    folded.starts_with("basic/") || folded.starts_with("scripts/") || folded == "meta-inf/macrosignatures.xml"
}

/// Whether a part of the other format is a file of an embedded object: by its role (an embedding, an object's own file or the picture that stands for it), or by its name (an `Object N`
/// entry or folder, or an entry of `ObjectReplacements/`: the `.odg` reader gives the file of an OLE object no role, `Other`).
pub(crate) fn is_object_part(part: &diacraft_doc::Part) -> bool {
    use diacraft_doc::PartRole;
    let named = part.name.starts_with("ObjectReplacements/")
        || part.name.strip_prefix("Object ").is_some_and(|rest| {
            let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
            digits > 0 && rest.get(digits..).is_some_and(|tail| tail.is_empty() || tail.starts_with('/'))
        });
    matches!(part.role, PartRole::Embedding | PartRole::ObjectFile | PartRole::ObjectReplacement) || named
}

/// Whether a part of the other format is a macro project, or a part of one: by its role, or by its name (**a part is judged by both, and either says it is**).
pub(crate) fn is_macro_part(part: &diacraft_doc::Part) -> bool {
    use diacraft_doc::PartRole;
    matches!(part.role, PartRole::MacroProject | PartRole::MacroSignature | PartRole::MacroData) || odf_macro_name(&part.name)
}

/// Whether `name` is a name a part of a newer `.diacraft` package may have (the same rules but for the entries an `.odg` makes).
pub(crate) fn native_entry_name_ok(name: &str) -> bool {
    let bare = name.strip_suffix('/').unwrap_or(name);
    let bytes = name.as_bytes();
    let drive = matches!((bytes.first(), bytes.get(1)), (Some(c), Some(b':')) if c.is_ascii_alphabetic());
    !(bare.is_empty()
        || name.len() > MAX_ENTRY_NAME_BYTES
        || name.starts_with('/')
        || name.contains('\\')
        || drive
        || name.chars().any(|c| c.is_control())
        || bare.split('/').any(|segment| segment.is_empty() || segment == "." || segment == ".."))
}

/// The content type a part is given in the package: the media type it had when that is one (a `type/subtype` of token characters), else `application/octet-stream`. A media type
/// comes from a file and may be anything.
pub(crate) fn content_type_of(media_type: &str) -> &str {
    let token = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&b));
    match media_type.split_once('/') {
        Some((kind, sub)) if token(kind) && token(sub) => media_type,
        _ => "application/octet-stream",
    }
}

/// The `Data` element as the model keeps it: DiaCraft's own settings and anything else the data holds, **without the items this build reads** (`skip`, by their place among the
/// children), which are the carrier's and not the document's.
pub(crate) fn raw_without(data: &El, skip: &std::collections::HashSet<usize>) -> diacraft_doc::RawElement {
    diacraft_doc::RawElement {
        name: std::sync::Arc::from(data.name.as_str()),
        attrs: diacraft_sheetxml::passthrough::all_attrs(data),
        children: data
            .children
            .iter()
            .enumerate()
            .filter(|(at, _)| !skip.contains(at))
            .map(|(_, node)| diacraft_sheetxml::passthrough::raw_node(node))
            .collect(),
    }
}

/// Puts a name on an item: its element, with DiaCraft's prefix where the data has one.
pub(crate) fn item_name(prefix: &str) -> String {
    if prefix.is_empty() { ITEM.to_owned() } else { format!("{prefix}:{ITEM}") }
}

/// An attribute holding text that XML may not hold as it is: the codec's own rule (`-b64` on the name and the bytes in base64), for a name from a person.
pub(crate) fn put_text(el: &mut El, name: &str, value: &str) {
    use diacraft_sheetxml::model::escape::{base64_encode, needs_base64};
    if needs_base64(value) {
        el.attrs.push((format!("{name}-b64"), base64_encode(value.as_bytes())));
    } else {
        el.attrs.push((name.to_owned(), value.to_owned()));
    }
}

/// An attribute written by [`put_text`].
pub(crate) fn get_text(el: &El, name: &str) -> Option<String> {
    use diacraft_sheetxml::model::escape::base64_string;
    match el.attr(name) {
        Some(value) => Some(value.to_owned()),
        None => el.attr(&format!("{name}-b64")).and_then(base64_string),
    }
}

#[cfg(test)]
mod tests {
}
