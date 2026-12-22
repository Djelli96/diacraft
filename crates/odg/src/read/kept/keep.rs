use std::mem::size_of;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};

/// The counts in front of what an `Arc` holds.
const ARC: usize = 16;

const CUSTOM: usize = priced(slot(size_of::<CustomProp>()) + 3 * held(ARC));

/// Items a package entry costs beside the bytes of its names: the [`Part`] behind its pointer, the list of relationships it points to (none, which is an allocation of its
/// own), its place in the list of parts and the three allocations of its name, its media type and its bytes, by the law of the memory tests a quarter above
const PART: usize =
    priced(held(ARC + size_of::<Part>()) + held(ARC + size_of::<Vec<diacraft_doc::Rel>>()) + slot(size_of::<Arc<Part>>()) + 3 * held(ARC));

/// Items a manifest row, a root or a typed field of `meta.xml` costs beside its strings: a pair of an `Arc<str>` and a list of attributes, and a place in a list.
const ENTRY: usize = (size_of::<(Arc<str>, RawAttrs)>() + ARC + size_of::<usize>()).div_ceil(ITEM_BYTES);

/// Charges the read `items` and `bytes` of the model's memory, in whole items, before what they pay for is made.
fn charge(r: &mut Reader<'_>, items: usize, bytes: usize) -> Result<(), OdgError> {
}

/// What attributes `(name, value)` cost: two items a pair, and the bytes of both strings.
fn pairs_cost(pairs: &[(String, String)]) -> (usize, usize) {
    let bytes = pairs.iter().fold(0usize, |sum, (k, v)| sum.saturating_add(k.len()).saturating_add(v.len()));
    (pairs.len().saturating_mul(2), bytes)
}

/// The attributes `pairs` as the model keeps them.
fn raw_attrs(pairs: &[(String, String)]) -> RawAttrs {
    RawAttrs::from_pairs(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())))
}

// ---- the font faces --------------------------------------------------------------------------------------------------------------------


/// Whether `node` is white space between elements, which is the file's layout and no content.
fn is_layout(node: &Node) -> bool {
pub(crate) fn meta(r: &mut Reader<'_>, tree: &El) -> Result<Option<Meta>, OdgError> {
    // The shape: one `office:meta` and nothing else but layout under the root, and nothing on `office:meta` itself that a field would lose.
    let mut names = Names::default();
    let root_mark = names.enter(tree);
    let mut holder: Option<&El> = None;
    let mut shaped = true;
    for node in &tree.children {
        match node {
            Node::El(el) if holder.is_none() && names.is(el, Ns::Office, "meta") && el.attrs.is_empty() => holder = Some(el),
            other if is_layout(other) => {}
            _ => shaped = false,
        }
    }
    let Some(holder) = holder.filter(|_| shaped) else {
        names.leave(root_mark);
        return Ok(None);
    };
    let out = meta_fields(r, &mut names, holder)?;
    names.leave(root_mark);
    Ok(Some(out))
}

/// `office:meta` of a flat drawing into [`Meta`] as `meta.xml`'s is (a flat file's `office:meta` is `meta.xml`'s): the same fields, kept the same way. `root`
/// is the flat document's root, whose namespace declarations the fields' names are read under. `None` when the element has attributes of its own (a namespace declaration is one), which a
/// package's `meta.xml` has no more than a flat one: the fields it holds stay in the file's own bytes, and the caller says so.
pub(crate) fn flat_meta<'t>(r: &mut Reader<'_>, root: &'t El, holder: &'t El) -> Result<Option<Meta>, OdgError> {
    if !holder.attrs.is_empty() {
        return Ok(None);
    }
    let mut names = Names::default();
    let root_mark = names.enter(root);
    let out = meta_fields(r, &mut names, holder);
    names.leave(root_mark);
    out.map(Some)
}

/// The fields of the `office:meta` element `holder`, whose names are read through `names`.
fn meta_fields<'t>(r: &mut Reader<'_>, names: &mut Names<'t>, holder: &'t El) -> Result<Meta, OdgError> {
    let mut out = Meta::default();
    let mut seen = [false; Field::COUNT];
    let mut typed = 0u32;
    for node in &holder.children {
        if is_layout(node) {
            continue;
        }
        let Node::El(child) = node else {
            continue;
        };
        r.saw_element();
        let mark = names.enter(child);
        let (ns, local) = names.element(child);
        let attrs = names.attrs(child);
        r.saw_attrs(child.attrs.len());
        if done {
            typed = typed.saturating_add(1);
        } else {
            // Kept whole, tied to the number of typed fields before it.
    charge(r, ENTRY, text.len())?;
    *slot = true;
    out.set(field, &text);
    if let Some(slot) = attrs
        .iter()
        .find(|attr| attr.ns == Ns::Diacraft && attr.local == "summary-property")
        .and_then(|attr| {
            let (name, slot) = match attr.value {
                "category" => ("DiaCraft.category", &mut out.props.category),
                "company" => ("DiaCraft.company", &mut out.props.company),
                "manager" => ("DiaCraft.manager", &mut out.props.manager),
                _ => return None,
            };
            // Only the element our writer makes is a summary slot. Keep other markup
            // (including newer attributes on the same marker) as a custom property.
            let has = |local, value| attrs.iter().any(|a| a.ns == Ns::Meta && a.local == local && a.value == value);
            (child.attrs.len() == 3 && has("name", name) && has("value-type", "string")).then_some(slot)
        })
        .filter(|slot| slot.is_none())
    {
        let text = child.text();
        charge(r, ENTRY, text.len())?;
        *slot = Some(Arc::from(text));
    let name = attrs.iter().find(|a| a.ns == Ns::Meta && a.local == "name").map(|a| (a.name, a.value));
    let kind = attrs.iter().find(|a| a.ns == Ns::Meta && a.local == "value-type").map(|a| (a.name, a.value));
    let text = child.text();
    let (items, bytes) = pairs_cost(&rest);
    let words = name.len().saturating_add(kind.map_or(0, |(_, v)| v.len())).saturating_add(text.len()).saturating_add(bytes);
    charge(r, CUSTOM + items, words)?;
    out.props.custom.push(CustomProp {
        format: Format::Odf,
        name: Arc::from(name),
        value_type: Arc::from(kind.map_or("", |(_, v)| v)),
        value: Arc::from(text.as_str()),
        raw: raw_attrs(&rest),
    });
    r.saw_element();
    charge(r, 2, node_bytes(node))?;
    out.kept.push(typed, raw_node_of(node));
    let held = element_cost(child);
    charge(r, held.saturating_add(1), 0)?;
    r.saw_elements(count_elements(child));
    out.kept.push(typed, RawNode::Element(raw_element(child)));
}

/// The bytes of a node that is no element, for its charge.
fn node_bytes(node: &Node) -> usize {
    match node {
        Node::Text(t) | Node::CData(t) | Node::Comment(t) => t.len(),
        Node::Pi { target, data } => target.len().saturating_add(data.len()),
        Node::El(_) => 0,
    }
}

/// A node that is no element, as the model keeps it.
fn raw_node_of(node: &Node) -> RawNode {
    match node {
        Node::El(el) => RawNode::Element(raw_element(el)),
        Node::Text(t) | Node::CData(t) => RawNode::Text(Arc::from(t.as_str())),
        Node::Comment(c) => RawNode::Comment(Arc::from(c.as_str())),
        Node::Pi { target, data } => RawNode::Pi { target: Arc::from(target.as_str()), data: Arc::from(data.as_str()) },
    }
}

/// The elements in `el`, itself counted, walked with a stack of their own.
fn count_elements(el: &El) -> u64 {
    let mut count = 0u64;
    let mut stack = vec![el];
    while let Some(here) = stack.pop() {
        count = count.saturating_add(1);
        stack.extend(here.elements());
    }
    count
}

// ---- settings.xml and the roots --------------------------------------------------------------------------------------------------------

pub(crate) fn settings(r: &mut Reader<'_>, tree: &El) -> Result<Arc<RawElement>, OdgError> {
    charge(r, element_cost(tree).saturating_add(1), 0)?;
    r.saw_elements(count_elements(tree));
    Ok(Arc::new(raw_element(tree)))
}

/// A flat drawing's `office:settings` as the tree of a `settings.xml` (a flat file's `office:settings` is `settings.xml`'s): an
/// `office:document-settings` root, written under the prefix the flat document's own root has and bound by the namespace declarations that root has, holding the element whole. The model
/// holds it as it holds a package's, so a package written from the model writes the settings the flat file had. Charged before it is made.
pub(crate) fn flat_settings(r: &mut Reader<'_>, root: &El, holder: &El) -> Result<Arc<RawElement>, OdgError> {
    let prefix = root.name.split_once(':').map_or("", |(prefix, _)| prefix);
    let name = if prefix.is_empty() { "document-settings".to_owned() } else { format!("{prefix}:document-settings") };
    let declarations: Vec<(String, String)> = root.attrs.iter().filter(|(k, _)| k == "xmlns" || k.starts_with("xmlns:")).cloned().collect();
    let (items, bytes) = pairs_cost(&declarations);
    charge(r, element_cost(holder).saturating_add(items).saturating_add(ENTRY), bytes.saturating_add(name.len()))?;
    r.saw_elements(count_elements(holder).saturating_add(1));
    r.saw_attrs(declarations.len());
    Ok(Arc::new(RawElement {
        name: Arc::from(name.as_str()),
        attrs: raw_attrs(&declarations),
        children: vec![RawNode::Element(raw_element(holder))],
    }))
}

// ---- the package ---------------------------------------------------------------------------------------------------------------------------

/// What an entry of the package is for, by its name: a macro project, a signature, an embedded object, its replacement picture, the thumbnail or an embedded font,
/// and anything else. A name ending in `/` is a folder of the same role as the files in it.
pub(crate) fn role_of(name: &str) -> PartRole {
    let object = name.strip_prefix("Object ").is_some_and(|rest| {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        digits > 0 && rest.get(digits..).is_some_and(|tail| tail.starts_with('/'))
    });
    if name.starts_with("Thumbnails/") && !name.ends_with('/') {
        PartRole::Thumbnail
    } else if name.starts_with("Basic/") || name.starts_with("Scripts/") {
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

/// What a package entry the model keeps as a part is not: the entries the model reads as something else.
fn is_read_elsewhere(name: &str, meta_held: bool, settings_held: bool, pictures: &HashSet<&str>) -> bool {
    match name {
        MIMETYPE_PATH | MANIFEST_PATH | "content.xml" | "styles.xml" => true,
        "meta.xml" => meta_held,
        "settings.xml" => settings_held,
        // DiaCraft's own entries (its document file and the entries its items name) are read by the reader of the items, and are no part of the OpenDocument package.
        _ => {
            name.get(..crate::ext::items::FOLDER.len()).is_some_and(|head| head.eq_ignore_ascii_case(crate::ext::items::FOLDER))
                || pictures.contains(name)
        }
    }
}

/// Puts what `meta.xml` (or a flat drawing's `office:meta`) gave in the model: the title, the properties and the fields kept whole.
fn put_meta(doc: &mut Document, meta: Option<Meta>) {
    if let Some(meta) = meta {
        if let Some(title) = meta.title {
            doc.title = title;
        }
        // **`dc:language` is the drawing's language**: the core language, as written, and `DocLangID`, when what is written is a language tag. A value
        // that says no language or is no tag (`German`) is the core language alone: the drawing is then in the language the person's settings say, or English.
        if let Some(language) =
            meta.props.language.as_deref().filter(|l| diacraft_doc::lang::parse(l).is_ok() && !diacraft_doc::lang::is_no_language(l))
        {
            let cell = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(language));
            Arc::make_mut(&mut doc.sheet).cells.insert(diacraft_doc::CellName::new("DocLangID"), cell);
        }
        doc.props = Arc::new(meta.props);
        doc.ext.make_mut().odf.meta = meta.kept;
    }
}

/// Puts what the read kept in the model: the font table, the title and the properties, `meta.xml`'s other fields, `settings.xml`, the roots, `mimetype`, the manifest's rows and the package
/// entries as [`Document::parts`]. `package` is `None` for a flat drawing, which has no package: its faces are all that it gives. `pictures` are the names of the entries the model holds
/// as pictures. Everything is charged before it is made.
pub(crate) fn apply(
    r: &mut Reader<'_>,
    doc: &mut Document,
    mut held: Held,
    package: Option<&Package>,
    pictures: &HashSet<&str>,
) -> Result<(), OdgError> {
    doc.fonts = Arc::new(std::mem::take(&mut r.faces).into_table());
    let Some(package) = package else {
        return Ok(());
    };
    // Which of `meta.xml` and `settings.xml` were read into fields: the others are package entries.
    // A flat drawing has no package: its faces, its `office:meta` and `office:settings`, held as a package's `meta.xml` and `settings.xml` are, and the attributes of its one
    // root, held as the roots of `content.xml` and `styles.xml` (the namespace declarations the markup it keeps needs), are all that it gives.
    put_meta(doc, held.meta.take());
    let ext = doc.ext.make_mut();
    if let Some(settings) = held.settings.take() {
        ext.odf.settings = Some(settings);
    }
    ext.odf.roots = std::mem::take(&mut held.roots);
    let (meta_held, settings_held) = (held.meta.is_some(), held.settings.is_some());
    put_meta(doc, held.meta.take());
    held.root(r, MANIFEST_PATH, &manifest.root_attrs)?;
    let ext = doc.ext.make_mut();
    if let Some(text) = package.mimetype_text() {
        charge(r, 1, text.len())?;
        ext.odf.mimetype = Some(Arc::from(text));
    }
    if let Some(settings) = held.settings.take() {
        ext.odf.settings = Some(settings);
    }
    ext.odf.roots = std::mem::take(&mut held.roots);
    let mut consumed = vec![false; manifest.entries.len()];
    let mut parts: Vec<Arc<Part>> = Vec::new();
    for entry in package.entries() {
        let name = entry.name.as_str();
        if is_read_elsewhere(name, meta_held, settings_held, pictures) {
            continue;
        }
        let bytes: Arc<[u8]> = if entry.folder {
            Arc::from(&[][..])
        } else {
            match package.part_shared(name) {
                Some(bytes) => bytes,
                // Damaged, and named by the package's warning: there are no bytes to keep.
                None => continue,
            }
        };
        if parts.len() >= MAX_PARTS {
            return Err(OdgError::TooComplex { what: "package entries", max: MAX_PARTS as u64 });
        }
        let row = manifest.position(name).and_then(|at| manifest.entries.get(at).map(|row| (at, row)));
        let (media_type, other): (&str, Vec<(String, String)>) = match row {
            Some((_, row)) => (
                row.media_type.as_deref().unwrap_or_default(),
                row.attrs.iter().enumerate().filter(|(at, _)| Some(*at) != row.media_type_at).map(|(_, p)| p.clone()).collect(),
            ),
            None => ("", Vec::new()),
        };
        let (items, pair_bytes) = pairs_cost(&other);
        let len = bytes.len() as u64;
        // The names and the media type are charged by their bytes, and the entry's own bytes to the media budget before the part is made.
        charge(r, PART + items, name.len().saturating_add(media_type.len()).saturating_add(pair_bytes))?;
        r.media_left =
            r.media_left.checked_sub(len).ok_or(OdgError::TooComplex { what: "bytes of package entries kept", max: r.limits.max_media_bytes })?;
        r.report.work.media_bytes = r.report.work.media_bytes.saturating_add(len);
        r.saw_attrs(other.len());
        if let Some((at, _)) = row
            && let Some(slot) = consumed.get_mut(at)
        {
            *slot = true;
        }
        parts.push(Arc::new(Part {
            format: Format::Odf,
            name: Arc::from(name),
            media_type: Arc::from(media_type),
            role: role_of(name),
            manifest: raw_attrs(&other),
            rels: Arc::new(Vec::new()),
            bytes,
        }));
    }
        if !*taken {
            let (items, bytes) = pairs_cost(&row.attrs);
            charge(r, ENTRY + items, row.full_path.len().saturating_add(bytes))?;
            r.saw_attrs(row.attrs.len());
            ext.odf.manifest_rows.push((Arc::from(row.full_path.as_str()), raw_attrs(&row.attrs)));
        }
    }
    for attrs in &manifest.unnamed_rows {
        let (items, bytes) = pairs_cost(attrs);
        charge(r, ENTRY + items, bytes)?;
        r.saw_attrs(attrs.len());
        ext.odf.manifest_rows.push((Arc::from(""), raw_attrs(attrs)));
    }
