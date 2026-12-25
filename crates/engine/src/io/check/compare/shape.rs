//! The phases of a shape's comparison.

mod text_marks;

use std::sync::Arc;

use diacraft_doc::{Owner, Shape, ShapeRef, Text, TextPart};

use super::super::class::Class;
use super::super::kept;
use super::super::meter::Stop;
use super::{Compare, RESOLVE_STEPS, kept_class, missing_kept, object_elements, without_object_elements};

impl Compare<'_> {
    /// (A file that is spliced into numbers its shapes by their place: the number is no content there.)
    pub(super) fn count_shape_number(&mut self, before: &Shape, after: &Shape) {
        if before.id != after.id && self.splice.is_none() {
            let found = after.id;
            self.count(Class::ShapeNumbers, 1, || format!("the shape is the file's shape {found}"));
        }
    }

    /// Whether the cells of the frame and the outline, and those of the text block, came back: what the model writer's markup spells of them is then not asked for again.
    pub(super) fn shape_text_foreign(
        &mut self,
        before: &Shape,
        (after, at): (&Shape, &(ShapeRef, ShapeRef)),
        sheet_flags: u32,
        counted: (u64, u64),
    ) -> Result<(u32, bool, bool), Stop> {
        let came_back = |class: Class, was: u64| self.tally.count(class) == was && sheet_flags & class.bit() == 0;
        let outline_back = self.odg_model && came_back(Class::Geometry, counted.0);
        let text_block_back = outline_back && came_back(Class::TextFormatting, counted.1);
        let mut flags = 0;
        self.links_of_a_written_shape(at.0.owner, before, after)?;
        if let Some(wanted) = before.text.as_ref() {
            // A text box the model writer wrote as a custom shape has what it held on the file's shape.
            let moved = self.odg_model.then(|| kept::box_on_the_shape(before, after, &self.meter)).flatten();
            flags |= self.text(wanted, after.text.as_deref(), moved.as_ref())?;
            flags |= self.marks_of_no_row(before, after, &at.1)?;
            if after.text.is_none() && !shows_words(wanted) && self.has_words_of_its_master(&at.1)? {
                flags |= self.flag(Class::Text, || "the shape shows none of its master's words, and shows them in the file".to_owned());
            }
        }
        if let Some(wanted) = before.foreign.as_ref() {
            self.foreign(wanted, after.foreign.as_deref());
        }
        Ok((flags, outline_back, text_block_back))
    }

    /// Whether the shape of the file at `at`, which has no text of its own, shows the words of its master's shape.
    fn has_words_of_its_master(&mut self, at: &ShapeRef) -> Result<bool, Stop> {
        self.step(RESOLVE_STEPS)?;
        let res = self.resolver_after();
        let master = res.master_step(at).ok().flatten().and_then(|step| res.shape(&step.shape));
        Ok(master.and_then(|shape| shape.text.as_deref()).is_some_and(shows_words))
    }

    /// Whether the save wrote the extrusion or the look of the shape at `at` again: a theme that changed changes what a shape shows and none of its cells.
    pub(super) fn shown_anew(&self, at: (u32, u32)) -> bool {
        self.beside.0.of(at) != self.beside.1.of(at) || self.beside.3.contains_key(&at)
    }

    /// What the shape kept beside its cells: attributes, elements, and each format's data.
    pub(super) fn shape_kept_attrs(&mut self, before: &Shape, after: &Shape) {
        if !self.attrs_kept(&before.raw, &after.raw) || !self.nodes_kept(&before.passthrough, &after.passthrough) {
            self.count(Class::KeptData, 1, || "what the shape kept beside its cells (attributes and elements)".to_owned());
        }
    }

    /// Whether the writer of the model stated the look that the shape `id` takes from its theme again, and whether the theme rounds its corners: what the file before said of the look, and of the
    /// outline of such a shape, is of the theme it had then.
    fn look_anew(&self, owner: Owner, id: u32) -> (bool, bool) {
        match owner {
            Owner::Page(page) if self.odg_model => {
                let look = self.beside.3.get(&(page, id));
                (look.is_some(), look.is_some_and(|look| look.cells.iter().any(|name| name.as_str() == "Rounding")))
            }
            _ => (false, false),
        }
    }

    /// The values `held` of the markup of the shape `before` that the file is asked for. `anew` says whether its extrusion and its look are written again: an extrusion whose cells changed since the
    /// read is written from them, and what the reader recorded of the old one, or of the old look, is not asked for.
    fn asked_markup<'h>(
        &self,
        held: &'h [diacraft_doc::Held],
        before: &Shape,
        outline_back: bool,
        anew: (bool, bool),
    ) -> std::borrow::Cow<'h, [diacraft_doc::Held]> {
        let mut asked = self.asked_held(held);
        if outline_back && self.meter.charge(asked.len()) {
            let wanted = |h: &&diacraft_doc::Held| !kept::spells_the_cells(h) && !diacraft_odg::write::is_stale_path(h, &before.sheet);
            asked = std::borrow::Cow::Owned(asked.iter().filter(wanted).cloned().collect());
        }
        asked = kept::without_bare_paragraph(asked, before, &self.meter);
        let old = |h: &diacraft_doc::Held| {
            diacraft_odg::write::is_stale_extrusion(h, &before.sheet)
                || anew.0 && diacraft_odg::write::is_extrusion_record(h)
                || anew.1 && kept::is_of_a_look(h)
        };
        if self.meter.charge(asked.len()) && asked.iter().any(old) {
            asked = std::borrow::Cow::Owned(asked.iter().filter(|h| !old(h)).cloned().collect());
        }
        asked
    }

    /// A shape that shows a bevel or a turn it does not hold has its extrusion written from what it shows.
    pub(super) fn shape_held_markup(
        &mut self,
        before: &Shape,
        after: &Shape,
        at: &(ShapeRef, ShapeRef),
        outline_back: bool,
        text_block_back: bool,
    ) -> u32 {
        let mut flags = 0;
        let effects = |shown: &diacraft_odg::ShownEffects| match at.0.owner {
            Owner::Page(page) => shown.of((page, before.id)).0.map(Arc::clone),
            _ => None,
        };
        let (shown_now, shown_was) = (effects(&self.beside.0), effects(&self.beside.1));
        let shows_other = shown_now.is_some() || shown_was.is_some();
        let (look_anew, rounded_anew) = self.look_anew(at.0.owner, before.id);
        // An extrusion the writer of the model makes again though no cell changed (an inherited bevel the shape takes no more).
        let remade = self.odg_model && diacraft_odg::write::remakes_extrusion(before, shown_now.as_deref(), shown_was.as_deref());
        if let Some(wanted) = before.ext.get() {
            let found = after.ext.get();
            let have: &[diacraft_doc::Held] = found.map_or(&[], |f| f.odf.held.as_slice());
            // A shape a save into the file rewrote holds the markup the file had before ([`Splice`]): it is not asked for.
            let rewritten = self.rewritten_here;
            let lost = if rewritten {
                0
            } else {
                let asked = self.asked_markup(&wanted.odf.held, before, outline_back, (shows_other || remade, look_anew));
                let have = kept::without_bare_paragraph(std::borrow::Cow::Borrowed(have), before, &self.meter);
                kept::held_lost_with_outline(&asked, &have, &self.meter, || {
                    let Some(found) = found else { return false };
                    let children = &found.odf.kept.kept;
                    !self.meter.charge(children.len().saturating_add(before.sheet.sections.len()))
                        || diacraft_odg::write::matches_flipped_outline(&before.sheet, children)
                })
            };
            flags |= self.flags(lost, "a held value of the shape did not come back");
            let empty = diacraft_doc::Kept::default();
            let kept = found.map_or(&empty, |f| &f.odf.kept);
            // The element of an embedded object (`draw:object`, `draw:object-ole`) is the object's: a VSDX file holds it as an embedding, which the shape reads back as the object, and an object that is
            // in neither form in the file is an object that did not come back (an `.odg`'s frame shows the replacement picture, and holds the object's element).
            let object_in_file = after.foreign.as_ref().is_some_and(|f| f.attr("ForeignType") == Some("Object"));
            let mut wanted_kept = kept::without_empty_paragraphs(without_object_elements(&wanted.odf.kept), before, &self.meter);
            let held_objects = object_elements(&wanted.odf.kept);
            if held_objects > 0 && !object_in_file && object_elements(kept) < held_objects {
                self.count(Class::Objects, 1, || "the element of the shape's object is not in the file".to_owned());
            }
            // **The model writer writes a turned or flipped shape's glue points again, and a flipped custom shape's geometry with its mirrors**: the rows and the cells that
            // say them were compared.
            let (mut found_kept, mut kept) = (None, kept);
            if self.pose_here && self.odg_model {
                wanted_kept = kept::without_row_glue_points(&wanted_kept, &before.sheet, &self.meter);
            }
            if text_block_back {
                wanted_kept = kept::without_flip_attributes(&wanted_kept, &self.meter);
                kept = found_kept.insert(kept::without_flip_attributes(kept, &self.meter));
            }
            if shows_other || remade {
                wanted_kept = kept::without_extrusion_attributes(&wanted_kept, &self.meter);
                let found = kept::without_extrusion_attributes(kept, &self.meter);
                kept = found_kept.insert(found);
            }
            if rounded_anew && outline_back {
                wanted_kept = kept::without_geometry_element(&wanted_kept, &self.meter);
                let found = kept::without_geometry_element(kept, &self.meter);
                kept = found_kept.insert(found);
            }
            if let Some(stated) = kept::with_handles_stated(&wanted_kept, &self.meter) {
                wanted_kept = stated;
            }
            if let Some(stated) = kept::with_handles_stated(kept, &self.meter) {
                kept = found_kept.insert(stated);
            }
            if let Some((was, now)) = kept::without_mirrored_caption_point(&wanted_kept, kept, &wanted.odf.held, &before.sheet, &self.meter) {
                wanted_kept = was;
                kept = found_kept.insert(now);
            }
            // Words typed into an empty text box: the model writer puts what the box held on the box of the words.
            wanted_kept = if self.odg_model { kept::without_filled_box(wanted_kept, before, after, &self.meter) } else { wanted_kept };
            if !rewritten && !self.markup_kept((&wanted_kept, wanted.odf.in_styles), (kept, found.is_some_and(|f| f.odf.in_styles))) {
                let class = kept_class(&wanted_kept, kept);
                let trace = self.trace_on;
                flags |=
                    self.flag(class, || format!("the shape's kept markup: {}", if trace { missing_kept(&wanted_kept, kept) } else { String::new() }));
            }
            if !self.rest_kept(&wanted.vsdx, &found.map(|f| f.vsdx.clone()).unwrap_or_default()) {
                self.count(Class::KeptData, 1, || "the VSDX elements the shape had no place for".to_owned());
            }
        }
        flags
    }
}

/// Whether a text shows anything: a character or a field.
pub(super) fn shows_words(text: &Text) -> bool {
    text.parts.iter().any(|part| match part {
        TextPart::Chars(chars) => !chars.is_empty(),
        TextPart::Fld { .. } => true,
        _ => false,
    })
}
