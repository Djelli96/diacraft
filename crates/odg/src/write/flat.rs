//! Saving a flat drawing, `.fodg`: a save that changes only what an edit touched, spliced into
//! the one document.
//!
//! A flat drawing is one XML document with no package, so a save has **no entries to copy, no manifest and no thumbnail**: the document's bytes are the whole file.
//!
//! * **An unedited save** writes the bytes it was given, whatever they are (a UTF-16 document, a document with a byte-order mark, one out of order): R34.
//! * **An edited save** splices the changes in one document **as the package writer splices `content.xml` and then `styles.xml`** ([`super::splice_part`]): the
//!   document is scanned as the one part and then as the other (the scan finds each by the root's children and by the kinds of page, and no more of it), each pass
//!   makes its edits in one sweep, and the second pass scans what the first made, so the names a pass gives to new styles are numbered over the one container of
//!   automatic styles that R32 reads (the second pass finds the first's in it; no list of the first's names is needed, and one is kept all the same). What the
//!   package writer adds to a part goes into the matching child: new automatic styles and page layouts into `office:automatic-styles` (made before
//!   `office:master-styles`, or before `office:body`, when the document has none), new common styles and markers into `office:styles`, split master pages
//!   into `office:master-styles`, font faces into `office:font-face-decls` (made before the first child R30 puts after it).
//! * **What is not a shape's or a style's** is written by a last pass over the document ([`housekeeping`]), in one scan and one sweep: DiaCraft's generator in
//!   `office:meta` (made as the first child, holding only `meta:generator`, when the document has none, with the meta namespace declared on it when the root does
//!   not declare it), the media type on the root when a kind is asked for (the rule for a template), and DiaCraft's extension, the one child in
//!   DiaCraft's namespace, which is written as the last child of the root, after `office:body`, or where the document already has it.
//! * `office:version` is never written, so a document's own is kept; a document in UTF-16 is read, and an edit of it is refused in words, since the
//!   container's scan cannot splice UTF-16.
//!
//! **What it costs** is the package writer's, counted in the same units ([`super::WriteWork`]): a pass scans the document once and copies it once, and the last pass
//! once more of each, so an edit of one shape of a document of `n` bytes scans it about three times (the pass, the last pass, and the check of the bytes made) and
//! copies it twice. A document of 256 MiB can pass the 1 GiB a save may scan, and a document past that is refused as `write_limit`, with nothing written.

use std::borrow::Cow;

use diacraft_doc::{Document, RawElement, RawNode};

use super::compare::{self, PageDiff};
use super::meta::{self, FlatPlan};
use super::parts::Source;
use super::scan::PartKind;
use super::splice::{escape_value, has_bad_char};
use super::{
    Beside, PartCtx, PartOut, Saving, WriteError, WriteOptions, WriteWork, Written, baseline_error, check_index, check_memory, growth, new_index,
    pages, save_limits, splice_part,
};
use crate::flat::{self as shape, Claim, Head};
use crate::index::{Fingerprint, ITEM_BYTES, OriginalPackage, PageSource};
use crate::limits::Limits;
use crate::{Form, Variant, read};
/// Whether `name` is an XML name, as far as a name written into an element or an attribute of the extension need be: no character that ends a name or starts
/// anything else.
fn is_name(name: &str) -> bool {
    let mut chars = name.chars();
    let start = chars.next().is_some_and(|c| c.is_alphabetic() || c == '_' || c == ':');
    start && chars.all(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '-' | '.' | '\u{B7}'))
}

/// A text as the content of an element: `&`, `<` and `>` escaped, a carriage return as a reference (a literal one reads back as a line feed).
fn escape_text(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' => out.push_str("&#13;"),
            other => out.push(other),
        }
    }
}

    enum Step<'a> {
        Open(&'a RawElement),
        Close(&'a str),
        Node(&'a RawNode),
    }
    let refuse = |why: &'static str| WriteError::Unsupported(why);
    let mut out = String::new();
    let mut stack = vec![Step::Open(root)];
    let mut depth = 0usize;
    while let Some(step) = stack.pop() {
        match step {
            Step::Node(RawNode::Element(el)) | Step::Open(el) => {
                depth += 1;
                if depth > MOST_EXTENSION_DEPTH {
                    return Err(refuse("DiaCraft's extension nested deeper than a document can hold"));
                }
                if !is_name(&el.name) {
                    return Err(refuse("DiaCraft's extension holds an element whose name is no XML name"));
                }
                out.push('<');
                out.push_str(&el.name);
                for (name, value) in el.attrs.iter() {
                    if !is_name(name) {
                        return Err(refuse("DiaCraft's extension holds an attribute whose name is no XML name"));
                    }
                    out.push(' ');
                    out.push_str(name);
                    out.push_str("=\"");
                    out.push_str(&escape_value(value, b'"'));
                    out.push('"');
                }
                if el.children.is_empty() {
                    out.push_str("/>");
                    depth -= 1;
                } else {
                    out.push('>');
                    stack
                    stack.push(Step::Close(&el.name));
                    stack.extend(el.children.iter().rev().map(Step::Node));
                }
            }
            Step::Close(name) => {
                depth = depth.saturating_sub(1);
                out.push_str("</");
                out.push_str(name);
                out.push('>');
            }
            Step::Node(RawNode::Text(text)) => escape_text(text, &mut out),
            Step::Node(RawNode::Comment(text)) => {
                if text.contains("--") || text.ends_with('-') {
                    return Err(refuse("DiaCraft's extension holds a comment that XML does not allow"));
                }
                out.push_str("<!--");
                out.push_str(text);
                out.push_str("-->");
            }
            Step::Node(RawNode::Pi { target, data }) => {
                if !is_name(target) || target.eq_ignore_ascii_case("xml") || data.contains("?>") {
                    return Err(refuse("DiaCraft's extension holds a processing instruction that XML does not allow"));
                }
                out.push_str("<?");
                out.push_str(target);
                if !data.is_empty() {
                    out.push(' ');
                    out.push_str(data);
                }
                out.push_str("?>");
            }
        if out.len() > MOST_EXTENSION_BYTES {
    if has_bad_char(&out) {
        return Err(refuse(super::splice::WORDS_XML_CHAR));
    }
    work.charge_copy(out.len(), limits)?;
    Ok(out)
}

/// The document with the last pass made (see the module documentation): `None` when nothing is to be written.
/// document's children and whose pictures go inline first ([`super::convert`]). See the module documentation.
pub(super) fn write(doc: &Document, original: &OriginalPackage<'_>, options: &WriteOptions, work: &mut WriteWork) -> Result<Written, WriteError> {
        if original.index.fingerprint().is_some_and(|f| *f != super::fingerprint_of(&opened)) {
        let (converted, notes) = super::convert::flatten(&mut opened, limits, work)?;
        super::unique::check_part(THE_DOCUMENT, &converted, limits, work)?;
/// [`write`] of a flat original.
    // What a save that asked for a kind writes of it: refused before the file is read when the root cannot say it.
    let media = media_to_write(head.as_ref(), options.variant)?;
    check_index(doc, original.index, limits)?;
    if original.index.fingerprint().is_some_and(|f| *f != flat_fingerprint(bytes)) {
    let beside = Beside::flat(bytes, original.index, grown);
    let (baseline, report) = read(bytes, &baseline_limits).map_err(|e| baseline_error(e, &baseline_limits, limits))?;
    // The markers the file's data gave the drawing read are taken out of it as they are of the model.
    check_memory(&cost, &beside, limits)?;
    diff.pages_plan = pages::plan(&mut Source::Flat(bytes), &diff, doc, (original.index, &report.masters.0), limits, work)?;
    // A flat drawing takes a layout of a background page edited where it is, and no other change of the master pages.
    // **A group's own data has no place in a flat file**: a package keeps it in the document file's `group` entries, which a flat drawing has none of, and the comparison above
    // leaves a group's data to them (`compare::classify`), so a change of it was no edit and was dropped without a word. Refused in words, edited or not, with nothing written.
    let elements = crate::ext::docfile::Elements { st: &diff.structure, held: original.index, fresh: &report.index };
    crate::ext::docfile::refuse_flat_group_data(doc, &baseline, &elements, work)?;
    // The shapes read as copies of another (their style carries a DiaCraft id an earlier shape carries): said on every save, edited or not.
    let copies = super::duplicate_notes(&report.index);
    // DiaCraft's extension is a model field of its own: it is written when the model has changed it from the document's.
    let extension_changed = doc.diacraft != baseline.diacraft;
    drop(baseline);
                super::unique::check_part(THE_DOCUMENT, &made, limits, work)?;
/// An edited save of a flat document: see the module documentation.
fn edited(
    original_bytes: &[u8],
    let by_part = |kind: PartKind| -> Vec<&PageDiff> {
    let mut outs: Vec<(PartKind, PartOut)> = Vec::new();
    let mut taken: Vec<(super::scan::Fam, String)> = Vec::new();
    let mut needs: std::collections::BTreeSet<super::markers::Def> = std::collections::BTreeSet::new();
    // The markers of DiaCraft's name that a style named before the save and none names after it: the second pass takes them out of `office:styles`.
    // In a flat document the first pass looks at every style of the document, so what it finds named no more is named by none.
    let mut orphans: std::collections::BTreeSet<super::markers::Def> = std::collections::BTreeSet::new();
    // Each pass scans what the one before made: the document is held as `current`, the original's bytes until a pass makes new ones.
    let mut current: Cow<'_, [u8]> = Cow::Borrowed(original_bytes);
        if pages.is_empty() && !(kind == PartKind::Styles && (!plans.is_empty() || background || !needs.is_empty() || !orphans.is_empty())) {
        if kind == PartKind::Styles && !needs.is_empty() {
            taken: &taken,
            markers: &needs,
            orphans: &orphans,
            styles: &super::newstyles::Plan::default(),
        let made = splice_part(&mut Source::Flat(&current), "office:document", kind, &pages, original.index, &ctx, None, limits, work, &mut notes)?;
        let (part, out) = made;
        taken.extend(out.styles.iter().map(|s| (s.family, s.name.clone())));
        if kind == PartKind::Content {
            needs.clone_from(&out.markers);
            orphans = super::orphaned_markers(&part, &out.marker_refs, limits, work)?;
        }
        current = Cow::Owned(part);
        outs.push((kind, out));
    }
    let mut index = new_index(original.index, &outs, cost, (doc, diff), (fingerprint, &super::GroupSides::default()));
    let bytes = if let Some(stamped) = super::member_places::stamp(&bytes, true, doc, &index, &outs, limits, work)? {
    super::check_pages(&bytes, true, pages_plan, limits, work)?;
    let mut tags: Vec<super::EditedTag> = Vec::new();
    tags.sort_unstable_by_key(super::EditedTag::key);
    super::self_check(&bytes, true, &index, &tags, limits, work)?;
    super::check_made_styles(&bytes, true, &outs, limits, work)?;
    super::check_made_texts(&bytes, true, &outs, limits, work)?;
    super::check_read_back(&bytes, &outs, limits, work)?;
    super::check_tier2(&bytes, &outs, limits, work)?;
    super::check_glue(&bytes, &outs, limits, work)?;
    super::check_made_kids(&bytes, true, &outs, limits, work)?;
    super::check_made_markers(&bytes, true, &outs, limits, work)?;
    // Last, so that a refusal of the checks above says what is wrong with the document first: no start tag of the document made names an attribute twice.
    super::unique::check_part(THE_DOCUMENT, &bytes, limits, work)?;
    // First among the writer's notes: a caller shows the first of them, and there is one note for each rectangle.
    let ask = super::scan::Ask { styles: true, ..super::scan::Ask::default() };
    let scan = super::scan::scan_part_asking(&bytes, PartKind::Styles, &ask, limits, work)?;
    let mut splicer = super::splice::Splicer::new(&bytes);
mod tests {
    use std::sync::Arc;

    use diacraft_doc::RawAttrs;

    use super::*;
        let mut out = String::new();
        escape_text("a&b<c>d\re'\"", &mut out);
}
