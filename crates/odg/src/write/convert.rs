//! A package written as a flat document: the parts of a package become the children of one
//! `office:document`, in the order, and its pictures go inline.
//!
//! Nothing is written again from a model: every child is a span of the part it was in, **copied as it was**, so what the flat reader reads of the result is what the
//! package reader read of the package, and the writer then splices the model's edits into the document as it splices any flat document
//! ([`super::flat`]).
//!
//! * `office:meta` is `meta.xml`'s, `office:settings` is `settings.xml`'s, `office:scripts` and `office:body` are `content.xml`'s, `office:styles` and
//!   `office:master-styles` are `styles.xml`'s, and `office:font-face-decls` and `office:automatic-styles` are both parts' at once: their contents are joined, `styles.xml`'s
//!   first. The root declares every namespace the parts' roots declare, in the order they first appear, and carries `office:version` as the first part that
//!   states one does (never raised), and `office:mimetype` as the package states it.
//! * **A picture goes inline**: a `draw:image` or a `draw:fill-image` whose `xlink:href` names a file of the package loses the href and holds the picture as
//!   `office:binary-data`, base64 in lines of 72 characters; a `draw:image` also gains `draw:mime-type` (the manifest's media type, else the picture's own signature),
//!   and a `draw:fill-image` does not (name that attribute for `draw:image` only).
//! * **What is refused, in words** (Q8 settles no rule for them): a part whose root holds what a flat document has no place for (a second child of one name, a
//!   foreign child or one of another part's kind, an attribute that is neither a namespace declaration nor `office:version`), an image with inline data beside an
//!   href that names a picture of the package, the two parts' automatic styles share a name (the flat document holds one container, and a name
//!   in both would be two styles of one name: renaming would have to rewrite every reference), two parts that bind one prefix to two namespaces, an
//!   embedded object or any other file a part's `xlink:href` names, `Basic/` or `Scripts/` (a flat document has no place for the code: macros are kept as bytes
//!   and these cannot be), a package part nothing here places, and a package with no `content.xml`. The thumbnail, `Configurations2/`, `manifest.rdf`, the manifest
//!   and `mimetype` have no place in a flat document and are left out, as R32 says; a signature file is left out and the save says the signature is gone.
use diacraft_container::xml_scan::{AttrSpan, Tag, TagKind, scan_tags, tag_attributes};

use super::scan::{Ask, Fam, PartKind, scan_part_asking};
use super::splice::{Splicer, escape_value};
use super::{SaveNote, WriteError, WriteWork};
use crate::Variant;
use crate::limits::Limits;
use crate::package::{DRAWING_MEDIA_TYPE, Opened, TEMPLATE_MEDIA_TYPE, href_entry, unescape};
const DRAW: &str = "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0";
const XLINK: &str = "http://www.w3.org/1999/xlink";

    let mut found = Look::default();
    let mut bound: HashMap<String, Vec<String>> = HashMap::new();
    let mut made: Vec<Vec<String>> = Vec::new();
    let mut spans: Vec<AttrSpan> = Vec::new();
    // The images (by place in `found.images`) whose end tag is not read yet, with their depth: the ones an `office:binary-data` may be a child of.
    let mut open_images: Vec<(usize, usize)> = Vec::new();
    let mut container = Work::default();
    let result = scan_tags::<WriteError>(bytes, &limits.container.xml, &mut container, |tag: &Tag<'_>| {
        if tag.kind == TagKind::Close {
            for prefix in made.pop().unwrap_or_default() {
                if let Some(stack) = bound.get_mut(&prefix) {
                    stack.pop();
                }
            }
            while open_images.last().is_some_and(|&(_, depth)| depth == tag.depth) {
                open_images.pop();
            }
            if tag.depth == 1
                && let Some(child) = found.children.last_mut()
            return Ok(());
        }
        spans.clear();
        if tag_attributes(bytes, tag.start, tag.end, &mut spans).is_none() {
        let mut declared = Vec::new();
        for a in &spans {
                    found.decls.push((prefix.to_owned(), uri.clone()));
                }
                bound.entry(prefix.to_owned()).or_default().push(uri);
                declared.push(prefix.to_owned());
            }
        }
        let (prefix, local) = tag.name.split_once(':').unwrap_or(("", tag.name));
        let uri = uri_of(&bound, prefix).unwrap_or_default().to_owned();
        let attr_uri = |name: &str, b: &HashMap<String, Vec<String>>| name.split_once(':').and_then(|(p, _)| uri_of(b, p).map(str::to_owned));
        if tag.depth == 0 {
            found.root = (tag.start, tag.end);
            for a in &spans {
                let name = text_at(bytes, a.name)?;
                if name.split_once(':').is_some_and(|(_, l)| l == "version") && attr_uri(name, &bound).as_deref() == Some(OFFICE) {
                    found.version = Some(unescape(bytes.get(a.value.0..a.value.1).unwrap_or_default()));
                } else if !(name == "xmlns" || name.starts_with("xmlns:")) {
                    found.root_attrs = found.root_attrs.saturating_add(1);
                }
            }
        } else if tag.depth == 1 {
            let empty = tag.kind == TagKind::Empty;
            found.children.push(Held {
                uri: uri.clone(),
        // An `office:binary-data` that is a child of the image whose start tag is the innermost one open: the image has data of its own.
        if uri == OFFICE
            && local == "binary-data"
            && let Some(&(at, depth)) = open_images.last()
            && depth.checked_add(1) == Some(tag.depth)
            && let Some(image) = found.images.get_mut(at)
        {
            image.has_data = true;
        }
            if has_local(bytes, &spans, "href")? {
                if found.images.len() >= MOST_PICTURES {
                found
                    .images
                    .try_reserve(1)
                    .map_err(|_| WriteError::Limit { what: "memory for the pictures of a part", max: found.images.len() as u64 })?;
                    open_images
                        .try_reserve(1)
                        .map_err(|_| WriteError::Limit { what: "memory for the pictures of a part", max: found.images.len() as u64 })?;
                    open_images.push((found.images.len(), tag.depth));
                }
                found.images.push(Image {
                    attrs: spans.clone(),
                });
            }
        }
        for a in &spans {
            let name = text_at(bytes, a.name)?;
            if name.split_once(':').is_some_and(|(_, l)| l == "href") && attr_uri(name, &bound).as_deref() == Some(XLINK) {
                if found.hrefs.len() >= 4_000_000 {
                found.hrefs.push(unescape(bytes.get(a.value.0..a.value.1).unwrap_or_default()));
            }
        }
        if tag.kind == TagKind::Empty {
            for prefix in declared {
                if let Some(stack) = bound.get_mut(&prefix) {
                    stack.pop();
                }
            }
        } else {
            made.push(declared);
        }
        Ok(())
    });
        Ok(()) => Ok(found),
/// The flat document of the package `opened`, and what the save says of it. See the module documentation.
    let (mut inline_bytes, mut pictures_inline) = (0u64, 0usize);
    // What the package holds beyond the parts: pictures its images name, which go inline, and what has no place.
    let mut inlined: HashSet<usize> = HashSet::new();
    let mut notes = Vec::new();
    let mut part_looks: Vec<(&str, &Vec<u8>, &Look)> = vec![("content.xml", &content, &content_look)];
    if let (Some(b), Some(l)) = (styles.as_ref(), styles_look.as_ref()) {
        part_looks.push(("styles.xml", b, l));
    }
    // Each part with its pictures inlined: the edits are against the part's own bytes.
    let mut made_parts: Vec<(&str, Vec<u8>)> = Vec::new();
    for (name, bytes, found) in &part_looks {
        let mut splicer = Splicer::new(bytes);
        let office = found.decls.iter().filter(|(p, u)| !p.is_empty() && u == OFFICE).map(|(p, _)| p.clone()).min();
                .find_map(|(k, a)| href_entry(&unescape(bytes.get(a.value.0..a.value.1)?), &index).map(|e| (k, e)))
            else {
                continue;
            };
            let (entry_name, folder) = names.get(entry).cloned().unwrap_or_default();
            let Some(office) = &office else {
            let at = opened.archive.position(&entry_name).ok_or(WriteError::Mismatch("a picture the package lists is gone"))?;
            let stated = opened.archive.entries().get(at).map_or(0, |e| e.size);
            inline_bytes = inline_bytes.saturating_add(stated.saturating_mul(4)).saturating_add(PER_PICTURE_BYTES);
            pictures_inline += 1;
            if inline_bytes.saturating_add(parts_bytes.saturating_mul(3)) > limits.max_write_memory || pictures_inline > MOST_PICTURES {
                    max: limits.max_write_memory,
                });
            }
            let data = opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?;
            let media = opened
                .manifest
                .entry(&entry_name)
            work.charge_copy(data.len().saturating_mul(2), limits)?;
            let attr = image.attrs.get(href_at).copied().ok_or(WriteError::Mismatch("an image's href is gone"))?;
            let draw = found.decls.iter().filter(|(p, u)| !p.is_empty() && u == DRAW).map(|(p, _)| p.clone()).min();
            inline_here.insert(entry);
        }
        inlined.extend(inline_here.iter().copied());
            if let Some(entry) = href_entry(href, &index)
                && !inlined.contains(&entry)
        let made = splicer.apply(work, limits)?;
        made_parts.push((name, made));
    }
    // What else the package holds.
    for (name, folder) in &names {
    super::picture::picture_type(bytes).map_or("application/octet-stream", |t| t.media)
}

    // The parts as they are now, looked through again: the pictures went inline, so the places moved.
    // What each part's root holds must have a place in the flat document: a child is taken once, by name, from its own part, and a root attribute has no place at
    // all, so each is refused in words and not dropped.
    for (found, placed) in [
        (Some(&content), &CONTENT_CHILDREN[..]),
        (styles.as_ref(), &STYLES_CHILDREN[..]),
        (meta.as_ref(), &META_CHILDREN[..]),
        (settings.as_ref(), &SETTINGS_CHILDREN[..]),
    // The two parts' automatic styles must not share a name: the one container would hold two styles of one name.
    names_are_disjoint(input.content, input.styles, limits, work)?;
    // The root: the declarations of every part's root, in the order they first appear, and the kind and the version the package states.
    let mut decls: Vec<(String, String)> = Vec::new();
    for found in [styles.as_ref(), Some(&content), meta.as_ref(), settings.as_ref()].into_iter().flatten() {
    let version = [Some(&content), styles.as_ref(), meta.as_ref(), settings.as_ref()].into_iter().flatten().find_map(|l| l.version.clone());
    // The root's start tag, then the children in the order, each on a line of its own: every piece is a span of a part (borrowed), or the join of two; the
    // document is made in one buffer whose memory is asked for first.
    let mut head = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    head.push_str(&format!("<{office}:document"));
    for (prefix, uri) in &decls {
    if let Some(version) = &version {
        head.push_str(&format!(" {office}:version=\"{}\"", escape_value(version, b'"')));
    }
    head.push_str(&format!(" {office}:mimetype=\"{media}\">"));
    let mut pieces: Vec<Cow<'_, str>> = Vec::new();
    let two = |local: &str| both(styles.as_ref(), input.styles, &content, input.content, local);
    for (look, bytes, local) in
        [(meta.as_ref(), input.meta, "meta"), (settings.as_ref(), input.settings, "settings"), (Some(&content), Some(input.content), "scripts")]
    {
    // The faces and the automatic styles: the two parts' contents joined, `styles.xml`'s first, under the first start tag.
    if let Some(joined) = join(&two("font-face-decls"), &office, "font-face-decls")? {
        pieces.push(joined);
    }
    if let Some((bytes, child)) = child(styles.as_ref(), input.styles, "styles") {
        pieces.push(Cow::Borrowed(text_of(bytes, &child)));
    }
    if let Some(joined) = join(&two("automatic-styles"), &office, "automatic-styles")? {
        pieces.push(joined);
    }
    if let Some((bytes, child)) = child(styles.as_ref(), input.styles, "master-styles") {
        pieces.push(Cow::Borrowed(text_of(bytes, &child)));
    }
    let Some((bytes, child)) = child(Some(&content), Some(input.content), "body") else {
    out.push_str(&head);
    for piece in &pieces {
    // The estimate is the length made, to the byte (no growth, no waste).
mod tests {
    use super::*;
}
