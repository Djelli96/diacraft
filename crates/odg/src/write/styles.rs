//! The automatic styles of a save: a
//! restyle writes into the shape's own automatic style, **cloning it first when other elements use it**, makes a new one when the shape names a
//! common style or none, takes out the styles no element names after the save, and renames nothing.
//!
//! * **What names a style** is found by one pass of the part ([`count_refs`]): every attribute whose value is the name of an automatic style, but
//!   the `style:name` of its own definition. That is every attribute of every vocabulary that could name a style (`draw:style-name`,
//!   `draw:text-style-name`, `text:style-name`, `style:parent-style-name`, `presentation:style-name`, ...), and a coincidence of values counts too:
//!   a style that a stray value keeps is kept, and a style that a stray value makes look shared is cloned, which are the safe errors.
//! * **A shared style is cloned**: the shape's attribute names a copy under the next free name ([`Names`]), the copy is put after the
//!   original, and the edit is made in the copy; the others keep the original, whose references fall by one. A style the shape alone names is
//!   edited where it is.
//! * **A shape on a common style, or on none** gets a new automatic style whose parent is that common style (none for none), which sets
//!   only the edited properties, put at the end of `office:automatic-styles`.
//! * **New names**: the prefix most of the file's automatic styles of the family use, and one more than the largest number any of
//!   them has with it in either part (`content.xml` and `styles.xml`). Nothing is renumbered.
//! * **Orphans** (delete): a style that something named before the save and nothing names after it is taken out, whether a delete or a
//!   restyle cut its last reference. A style nothing named in the file as it was is the file's own and is not touched.
//!
//! **Cost**: the references are found in one pass and kept sorted, a delete takes the references inside the unit it removes by two searches, a
//! clone costs the style's own bytes, and the orphans are found in one walk of the styles: linear in the part, counted ([`WriteWork`]).
use super::attrs::TagEdit;
use super::emit::Pfx;
use super::frame::Editor;
use super::lengths::{length_text, same};
use super::scan::{AutoStyles, Fam, ScanShape, Scopes, StyleDef};
use super::splice::Splicer;
use super::stylemap::{GRAPHIC, Op, StyleEdit, Val, ops_for};
use super::{WriteError, WriteWork};
use crate::limits::Limits;
use crate::read::names::Ns;
use crate::read::units::{LenUnit, length};
/// The names of the automatic styles of both parts, and what a new name is made from.
    taken: HashSet<String>,
    series: HashMap<u8, Series>,
}

/// The references to automatic styles in a part: how many names each of `defs`, and where, sorted by place (the offset of the value).
/// The attributes of the graphic properties of a style that no cell reads (namespace, local name, value), and whether that is all the model's kept style of the name holds.
/// **The rest of what the style kept is in [`KeptRest`]**: the caller that knows the style's name finds it and hands it to [`Editor::new_style_with`] with the rest.
    fn bytes(&self) -> usize {
    pub own_bound: super::kept::Bindings,
    opened: bool,
    by_name: HashMap<String, Vec<usize>>,
    /// What named each style in the part as it was, and what names it now (a delete takes references with it, a restyle moves one).
    total: Vec<u32>,
    live: Vec<i64>,
    /// The references by place: where a delete finds those inside the unit it removes.
    refs: Vec<(usize, u32)>,
    removed: Vec<bool>,
    pub remainder_bound: Option<super::kept::Bindings>,
    tier2: HashMap<usize, std::sync::Arc<HeldDia>>,
}
pub(crate) type TextRemainders = (HashMap<(bool, String), usize>, super::kept::Bindings);

    fn graphic(&self, name: &str) -> Option<usize> {
    fn is_automatic(&self, name: &str) -> bool {
    fn charge_one(&mut self) -> Result<(), WriteError> {
    fn props_element(&mut self, scope: u32, ops: &[Op], ext: &(String, String), wrote: &mut Vec<(Ns, &'static str)>) -> Result<String, WriteError> {
        // searched for each of the other's: the work is the two lists, charged before it is done (the security review).
        tier2: Option<&super::own::Tier2Edit>,
        let mut ops = ops_of(edit)?;
        // What the caller says besides the restyle: a flipped picture's `style:mirror` and the colour of an extrusion's sides.
        let more = !extra.is_empty();
        ops.extend(extra);
        // The parent the shape's automatic style names after the edit, when its links changed: the name of the style sheet the links name, or none for the root.
        let parent: Option<Option<String>> = match edit.parent {
            None => None,
            Some(0) => Some(None),
            Some(id) => Some(Some(
                self.style_names
                    .get(&id)
                    .cloned()
                    .ok_or(WriteError::Unsupported("a shape's links naming a style sheet whose name the file cannot say"))?,
            )),
        };
        let mut tag = TagEdit::new(self.bytes, shape.open, shape.scope, self.work)?;
        let at = tag.find(&mut self.scopes, Ns::Draw, "style-name", self.work);
        let current = at.map(|a| tag.text(a));
        let (held, live) = {
            let book = self.book.as_ref().ok_or(WriteError::Mismatch("a restyle without the styles of the part"))?;
            let held = current.as_deref().and_then(|n| book.graphic(n));
            if let Some(name) = current.as_deref()
            (held, held.and_then(|i| book.live.get(i).copied()).unwrap_or(0))
        };
        // The shadow the style says after the edit, where the edit changed it: DiaCraft's data of the shadow is made against it.
        let shadow = match tier2 {
            Some(t) if t.shadow => Some(self.shadow_after(held, &ops)?),
            _ => None,
        };
        // What DiaCraft's extension carries of the shape after this edit, when it is not what the style carries now.
        let merged = match tier2 {
            Some(t) => self.merged_dia(held, t, page_at, shadow.as_ref())?,
            None => None,
        };
        let (dia, carried) = match merged {
            Some((attrs, carried)) => (Some(attrs), Some(std::sync::Arc::new(carried))),
            None => (None, None),
        };
            let widths = self.marker_widths_after_weight(i, edit)?;
            ops.extend(widths);
            // The same for the form of a dash of DiaCraft's own, which follows the cap.
            let dash = self.dash_after_cap(i, edit)?;
            ops.extend(dash);
        self.note_markers(&ops);
        // The style says already whether the frame grows with its text, or it does not: only an attribute of its own counts ("has none").
        let has_grow = match held {
            Some(i) => {
                let def = self.def_of(i)?;
                        let style_tag = TagEdit::untracked(self.bytes, props.open, props.scope, self.work)?;
                        style_tag.find(&mut self.scopes, Ns::Draw, "auto-grow-height", self.work).is_some()
                    }
                    None => false,
                }
            }
            None => false,
        };
                let def = self.def_of(i)?;
                // gives (S1: the statement that took the entry out here changed nothing and no test could tell it, so it is gone).
                self.edit_in_place(&def, &ops, dia.as_deref())?;
                self.set_parent(&def, parent.as_ref())?;
                let def = self.def_of(i)?;
                // The copy holds the whole style: charged against what the reader reads of one part before it is made.
                let items = self.style_items(&def)?.saturating_add(ops.len() as u64);
                self.work.charge_tree_items(items, self.limits)?;
                let book = self.book_mut()?;
                let copy = self.clone_style(&def, &name, &ops, dia.as_deref(), parent.as_ref(), &mut wrote)?;
                self.splicer.insert(def.end, copy);
                self.name_style(&mut tag, at, &name)?;
                self.noted(&name, wrote)?;
                let name = self.book_mut()?.names.next(Fam::Graphic);
                let text = self.new_style(&name, parent_name, &ops, dia.as_deref().unwrap_or(&[]), &mut wrote)?;
                self.put_style(text)?;
                self.name_style(&mut tag, at, &name)?;
                self.noted(&name, wrote)?;
            }
        }
        Ok(carried)
    /// the first time, and each use of it after that takes a copy (the security review). Every use, the first included, is charged what the decode took,
    /// removals are taken out in one pass over a set, and every loop is charged to the save's steps before it runs (the security review: a `find` or an `any` in a
    /// loop was a pass for each turn of it, and was not counted).
    fn merged_dia(
        &mut self,
        held: Option<usize>,
        t: &super::own::Tier2Edit,
        let was = if t.copy {
            std::sync::Arc::new(HeldDia { pairs: self.owned_dia(held)?, tier2: crate::ext::payload::Tier2::default(), items: 0 })
        } else {
            self.held_dia(held)?
        };
            && !super::extrude::brings_a_record(t)
            && shadow.is_none_or(|markup| !super::shadow::needs_data(&t.model.sheet, markup))
        {
            return Ok(None);
        }
        let mut t1 = was.tier2.clone();
        // What tier 3 found stale when the file was read is left out of what the style will carry: the model holds the markup's own reading of it.
        crate::ext::tier3::drop_stale(&mut t1, &t.stale);
        let (m, d) = (&*t.model, &t.delta);
            self.work.charge_steps(m.sheet.sections.len())?;
            crate::ext::tier3::keep_inherited(&mut t1, m);
        }
        // What the style carries follows the model.
        self.work.charge_steps(t1.cells.len().saturating_add(t1.sections.len()).saturating_add(m.sheet.sections.len()))?;
        follow_model(&mut t1, m);
        self.work.charge_steps(put.saturating_add(taken).saturating_add(t1.sections.len()).saturating_add(t1.gone.len().saturating_mul(2)))?;
        add_edit(&mut t1, d);
        if (t.copy || was.pairs.is_empty())
            self.work.charge_steps(1)?;
            t1.cells.insert(diacraft_doc::CellName::new("TxtAngle"), angle.clone());
            self.work.charge_steps(t1.cells.len().saturating_add(t1.gone.len()))?;
        follow_fields(&mut t1, m, d.fields);
        // The shadow's cells against the shadow the style says now, in place of what the edit and the style carried of them.
        if let Some(markup) = shadow {
            self.work.charge_steps(t1.cells.len().saturating_add(t1.gone.len()))?;
            super::shadow::restate(&mut t1, &m.sheet, markup);
        }
            self.work.charge_steps(t1.connects.len().saturating_mul(now.len()))?;
        // What the data says of an extrusion is whole once it says anything of one, and its record is as this save leaves the extrusion.
        self.work.charge_steps(crate::extrusion::CELLS.len().saturating_add(t.stale.len()))?;
        let restated = super::extrude::restate(&mut t1, t);
        self.work.charge_steps(t1.gone.len())?;
        give_id(&mut t1, t.id);
        let outline = Self::outline_now(t);
        crate::ext::tier3::restamp(&mut t1, &was.tier2, t.natives.as_ref(), outline);
        if let Some(markup) = shadow {
            self.work.charge_steps(t1.gone.len())?;
            super::shadow::stamp(&mut t1, markup);
        }
        // read says (`write_counted`), as the model writer does for a new shape's text. Rows the file held no fingerprint for get none, as before, and cost no second pass.
                match self.work.formats.get(&(page_at, t.id)) {
                    Some(made) => {
                        t1.fps.insert(format, made.text());
                    }
                    None => self.work.words_unstamped = true,
        self.work.charge_steps(d.inherited_written.len())?;
        super::extrude::stamp_restated(&mut t1, &restated, t.natives.as_ref());
        // The fingerprints of an extrusion this save writes, each for a cell the data carries.
        self.work.charge_steps(t.extruded.len())?;
            Ok(None) => return Err(WriteError::Unsupported(super::splice::WORDS_XML_CHAR)),
        self.work.charge_steps(was.pairs.len().saturating_add(attrs.len()))?;
            add_edit(&mut t1, &super::own::Tier2Delta { cells: d.read_as.clone(), ..Default::default() });
        }
        Ok(Some((written, t1)))
    fn outline_now(t: &super::own::Tier2Edit) -> crate::ext::tier3::OutlineNow {
        use crate::ext::tier3::OutlineNow;
        match t.outline {
            super::own::OutlineWrite::No => OutlineNow::File,
            super::own::OutlineWrite::Path | super::own::OutlineWrite::Other => OutlineNow::Unknown,
            super::own::OutlineWrite::Whole(fp) => OutlineNow::Whole(fp),
            // Only a custom shape's path is a part of an outline whose other parts are the file's.
            super::own::OutlineWrite::Written(path) => {
            let Some(own) = super::markers::key_of(&tag.text(at)) else { continue };
            let weight_pt = super::markers::weight_pt(line("LineWeight")).map_err(WriteError::Unsupported)?;
            let class = super::markers::class_of_cell(line(size)).map_err(WriteError::Unsupported)?;
            // The band class changes with the weight, so the marker is named again with its width (the marker is the number and the band class).
            let plan = super::markers::plan(own.number, class, weight_pt).map_err(WriteError::Unsupported)?;
            out.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: width, val: Val::Text(super::markers::points_text(plan.width)) });
            // The line ends, the gradient and the hatch a fill names and the dash a line names: each of DiaCraft's own name is added to `office:styles` when the file lacks it.
                && let Some(def) = super::markers::Def::of_name(t)
        sub.replace(name_at.0, name_at.1, super::splice::escape_value(name, b'"'));
    /// the style's graphic properties in ODF's namespaces (namespace, local name and value, put after what `ops` write and before DiaCraft's own), and `rest` the rest of it
    /// The style's own attributes, the foreign attributes and the children of its graphic properties, and its other children.
        let escape = |t: &str| super::splice::escape_value(t, b'"');
                    let binding = format!(" xmlns:{prefix}=\"{}\"", super::splice::escape_value(uri, b'"'));
                    attrs.push_str(&format!(" {qname}=\"{}\"", super::splice::escape_value(value, b'"')));
        let (prefix, declare) = match self.scopes.prefix_for(scope, crate::write::scan::DIACRAFT_URI, self.work) {
                let declare = format!(" xmlns:{fresh}=\"{}\"", crate::write::scan::DIACRAFT_URI);
            text.push_str(&format!(" {prefix}:{local}=\"{}\"", super::splice::escape_value(value, b'"')));
        (Some(head), Some(tail)) if same_start(to) => Ok(format!("{head}{}{tail}", super::splice::escape_value(name, b'"'))),
fn add_edit(t1: &mut crate::ext::payload::Tier2, d: &super::own::Tier2Delta) {
    use crate::ext::names::Gone;
mod tests {
    use super::*;
        let mut d = super::super::own::Tier2Delta::default();
        let mut d = super::super::own::Tier2Delta::default();
            content
                .iter()
                .map(|n| (if n.starts_with("gr") { Fam::Graphic } else { Fam::Paragraph }, *n))
                .chain(std::iter::once((Fam::Graphic, "gr12"))),
}
