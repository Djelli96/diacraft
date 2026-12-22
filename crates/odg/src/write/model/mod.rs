//! The model writer: an `.odg` written from the model alone (the native-format design's §3.4, §4.1, §4.4 and §4.5).
//!
//! [`super::write_with`] with **no original** is this: a drawing that has no file (one made new, or read from a `.diacraft`, or from a file in the other format) is written without
//! one. It is **the splice writer run on a package made for the occasion**, in three steps:
//!
//! 1. **The plan** ([`plan::of`]): what the model asks of the package, and what it cannot say. The first page that is not a background gives the size the package is made for, the kind
//!    (a drawing or a template) is the one asked for or the model's own, and the parts the model holds are put in order. **What an `.odg` cannot say and carries in DiaCraft's own folder
//!    (not written yet) is refused in words and never left out**: a part of a VSDX file other than its thumbnail, a part of a newer DiaCraft, a document property ODF has no field for,
//!    and the document markup of a VSDX file.
//! 2. **The package** ([`package::build`]): [`crate::base::parts`] gives `content.xml` and `styles.xml` of one page and the layers; `meta.xml` ([`meta`]), `settings.xml` and the manifest
//!    ([`manifest`]) are written from what the model holds in their place; the model's own package entries (`Basic/`, `Scripts/`, the folders of embedded objects and their replacement
//!    pictures, `Configurations2/`, embedded fonts, signatures, `manifest.rdf`, the thumbnail, any other) are put in as they are, each with its row. This is the package **at document and package
//!    level**: what a splice would call the file as it was read.
//! 3. **The splice**: the package is read, as a file the drawing was opened from is, and [`super::write_counted`]'s splice is given it as the original. Every page of the model but the one the package was
//!    made for is a new page, every shape a new shape, and what the model holds of the document that the package lacks is DiaCraft's document file's, as for any save. **A shape the splice
//!    writer cannot write as a new one is refused in its words** ([`SaveNote::NewShapeUnwritten`](crate::SaveNote::NewShapeUnwritten) says what a new shape held that was not written):
//!    closed those, shapes and text (a shape's text is written from the model by `write/text/model.rs`).
//!
//! **Content stamp** ([`WriteOptions::content_unchanged`](crate::WriteOptions::content_unchanged), design 4.4): with it, `meta.xml`'s generator and the thumbnail are written as the model holds
//! them (the splice writes neither); without it, the generator is DiaCraft's and the thumbnail is the one passed, as an edited save writes them. A package with a signature gets the stale-signature
//! note every time: the parts a signature covers always differ after a trip (4.4).
//!
//! **Determinism** (§1.6): the same model and options give the same bytes. Nothing here reads a clock or iterates a hash; the entries are in one order, and [`diacraft_container`]'s writer
//! writes a fixed time.
//!
//! **Cost and memory.** A part's bytes are the model's (`Arc`), and the package made holds them once more, the read of it a third time, and the package the splice makes a fourth: the plan refuses a
//! model whose parts would pass [`Limits::max_write_memory`] that way **before anything is made** (from the lengths the parts state), in the splice's own words
//! ([`WriteError::Limit`], "bytes of memory a save holds"), and every buffer the package takes is made by `try_reserve` ([`diacraft_container::zip::ArchiveWriter`]).
mod settings;
pub(super) mod sheets;

pub(super) use self::document::slot_pages;

#[cfg(kani)]
pub(crate) use document::Left;
#[cfg(kani)]
pub(crate) use layer_set::chosen_flags;
use super::{Form, OriginalPackage, SaveNote, WriteError, WriteOptions, WriteWork, Written};
use crate::{Limits, OdgError, read};
/// holds** (PNG, JPEG, GIF, BMP, EMF, SVG and WebP, by their first bytes: [`super::picture::media_type_of`]; WMF, TIFF and bytes of no kind are none), on a page, in a group or not. A save of such a drawing as an `.odg` writes every picture as a new
/// one and refuses it ([`super::picture::WORDS_NOT_DRAWN`], which `picture_text` says of the frame it is writing too). An evidence run found that the crossing finished where the plain visit refused, and
            let undrawn = super::shapes::is_new_picture(shape)
                && shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).is_some_and(|media| super::picture::media_type_of(media).is_none());
            if undrawn {
                return Some(super::picture::WORDS_NOT_DRAWN);
/// Writes the drawing `doc` from the model alone: see the [module documentation](self).
    let ordered = crate::write::structure::file_order(doc);
        super::meta::check_thumbnail(thumbnail, limits)?;
    }
    if options.form == Some(Form::Flat) {
        return Err(WriteError::Unsupported(WORDS_FLAT));
    if let Some(words) = model_refusal(doc) {
        return Err(WriteError::Unsupported(words));
    }
    // A VSDX OLE object is written as an ODF object frame: the model it is rewritten in is the one this save writes (objects.rs).
    let carried = objects::carry(doc, work)?;
    let (doc, carried_rels) = match &carried {
        Some(c) => (&c.doc, c.rels.clone()),
        None => (doc, std::collections::HashSet::new()),
    };
    // The relationships that named the objects the save wrote as object frames are no held data: the frames say them.
    let stripped;
    let doc = if carried_rels.is_empty() || doc.vsdx.is_none() {
        doc
    } else {
        let mut d = doc.clone();
        if let Some(held) = d.vsdx.as_mut() {
            Arc::make_mut(held).rels.retain(|r| !carried_rels.contains(&(r.source.to_string(), r.id.to_string())));
        }
        stripped = d;
        &stripped
    };
    work.drop_macros = options.drop_macros;
    let plan = plan::of(doc, options, &carried_rels)?;
    let built = package::build(doc, &plan, options, work)?;
    let base = built.bytes;
    // The package is read as the file a drawing was opened from is, for the index the splice maps the model's shapes by.
    let mut index = {
        let (_, report) = read(&base, limits).map_err(made_error)?;
        report.index
    };
    // The page the package is made for is the model's first page: the splice matches pages by `ID`, and the package, which has no document file to say it, reads its page as number 0.
    // (A model that holds pages the `.odg` reader made has the package made with those pages, in the model's order: each is given its `ID`.)
    // The model as a read of the package gives it back: the properties are the ones the package says (a VSDX property is an ODF one).
        limits: limits.clone(),
    let mut spliced = super::write_taken(&model, Some(&OriginalPackage { bytes: &base, index: &index }), &splice, work);
    // **A text carried in DiaCraft's data is stamped with the formatting its markup says**: what the first pass wrote is read as any file is, and the second pass writes the same file
    // with each such shape's `diacraft:fp-format` made from what the read gave. A read that cannot be made (a file past what a save may hold beside the model, or a drawing the reader refuses) leaves the
    // first pass's file, which has no `fp-format`: the carried text is then judged by its characters alone, as it was.
    if let Ok(first) = &spliced
        && work.carried_texts > 0
        && let Some(formats) = formats_of(&first.bytes, &model, limits, work)
    {
        // The second pass is of the same drawing: the shapes the first chose to write as rectangles are its too, with no second measure. It starts with what the first took of the caps (CodeRabbit
        // s3-05 #12), may hold less memory by the first file held beside it, and one the caps no longer hold keeps the first pass's file, with what it took counted.
        let chosen = std::sync::Arc::clone(&work.outline_over);
        let second = super::beside_first(&splice, first.bytes.len());
        match super::write_taken(&model, Some(&OriginalPackage { bytes: &base, index: &index }), &second, work) {
            Err(e) if super::budget::past_what_a_save_may_take(&e) => {
            result => spliced = result,
        }
    }
    let mut written = spliced?;
    drop(base);
        let left = built.left;
    // The parts a signature covers always differ after a trip (design 4.4): the signature is kept, and no longer matches.
    if plan.signed && !written.notes.contains(&SaveNote::SignatureStale) {
    Ok(written)
}

// The next read of a first pass, for the formatting it wrote, gives nothing on the calling test's thread, as a file too large to read beside the save does.
#[cfg(test)]
std::thread_local! {
    pub(super) static REFUSE_NEXT_FORMATS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    #[cfg(test)]
    if REFUSE_NEXT_FORMATS.replace(false) {
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}
