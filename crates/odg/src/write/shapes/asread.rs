//! A shape of the model path written back **as it was read** (the native-format design's §3.3, §3.4 and §4.4).
//!
//! A shape the `.odg` reader made holds, in its `odf` slot, the element it was read from (`draw:rect`, `draw:polygon`, `draw:line`, ...), the automatic style it named, the unit
//! each length was written in where no cell spells it, the values of its element that cells only approximate (the frame, the layer, a circle's centre form, a rectangle's corners, a
//! polygon's view box, a path's data, a connector's route and type), and whether its element held a bare `text:p`. **While the values' stamps hold, the shape is written as it was
//! read**: its own element, on the style name the file gave it, with its lengths in the units the file wrote them in, and a layer and a text style name only where the file had them.
//! **When a stamp no longer holds** (the shape was edited) the shape is written from its cells as a new shape is, but for the style: a shape keeps its style name while the style's own
//! cells are as they were, and takes a style of its own, under a name no shape holds, when they are not.
//!
//! * **Which element is written.** A plain shape (`draw:rect`, `draw:ellipse`, `draw:circle`, `draw:regular-polygon`, `draw:polygon`, `draw:polyline`, `draw:path`, and a text
//!   frame) is written as its element while the stamp of its outline (the `Geometry` sections) holds, and the frame is one the element can say (a flip of a shape that was not flipped
//!   is not). A circle or an ellipse given by its centre is written in that form while it is not turned. Any other shape is written as the element the writer writes for its kind
//!   (a line, a connector, a custom shape, a picture frame), with the layer, the style name and the units of the file.
//! * **The frame.** The frame the shape was read with is held as written when the element had a `draw:transform`; it is written as held while the size, the turn and the place of the
//!   frame are as they were, with its last translation moved by what the frame moved otherwise (the rest of the transform as written), and from the cells when its size or turn changed.
//!   A frame with no transform is written from the cells, each length in the unit it was read in: the unit the cell shows, else the unit the shape's `units` hold, else the page's.
//! * **The style.** A held name is written once: a second shape that names it and has the same style writes no second one. A name that two different styles would take is not given
//!   twice: the second gets a fresh name, and the fresh names skip every name a shape holds ([`held_graphic_names`]). A shape that named no style and has nothing for one gets none.

use std::collections::HashSet;

use diacraft_doc::{Document, Held, HeldGroup, RawAttrs, RawElement, RawNode, Shape, Sheet};
use diacraft_sort::SharedSort as _;

use super::{Editor, Element, Kind, NewShape, NewWrote, TierCtx, WriteError, native, rebuilt_connection, refuse, static_name, turn_and_flips};
use crate::read::names::Ns;
use crate::read::units::{LenUnit, length};
use crate::read::{HeldValue as Value, frame_read, transform_map, turn_beside_mirrors};
use crate::write::compare::PageDiff;
use crate::write::emit::Pfx;
use crate::write::kept::{Bindings, own_binding};
use crate::write::lengths::{length_text, same, unit_of_suffix, unit_of_word};
use crate::write::own::{self, Pose};
use crate::write::scan::Fam;
use crate::write::splice::has_bad_char;
use crate::write::stylemap::{GRAPHIC, Op, Val};
use crate::write::styles::{KeptAttr, KeptAttrs, KeptRest, Written};
use crate::write::transform::{placing, translated};
pub(super) fn attr_ns(name: &str) -> Option<(Ns, &str)> {
    if !crate::write::kept::is_qname(name) {
    Ok((uri == Some(crate::write::scan::STYLE_URI)).then_some(local))
}

pub(super) fn text_box_keeps_element(read: &AsRead) -> bool {
pub(super) fn is_form_control(shape: &Shape) -> bool {
/// What a shape the `.odg` reader made held, as the model writer reads it (see the module documentation).
        if !found || !crate::write::kept::is_ncname(&out.element) {
    /// document file and the markup tell a styled group by this one answer ([`super::super::groups::names_a_style`]).
    fn held_unit(&self, attr: &str) -> Option<LenUnit> {
struct Now {
    centre: (f64, f64),
    size: (f64, f64),
    angle: f64,
    flipped: bool,
}

    fn against(&self, held: &[(String, String)], height: f64) -> Was {
pub(super) fn place_as_read(read: &AsRead, mirrors: (bool, bool)) -> (f64, (bool, bool)) {
pub(super) fn size_as_read(read: &AsRead) -> Option<(f64, f64)> {
    pub(super) fn ends_as_read(&self, read: &AsRead, ends: [(f64, f64); 2]) -> bool {
    pub(super) fn held_route(&self, pfx: &Pfx, held: &[(String, String)]) -> Result<String, WriteError> {
    pub(super) fn in_cell_units(&self, ops: Vec<Op>, sheet: &Sheet) -> Vec<Op> {
                    (crate::write::stylemap::Val::Length(inches), Some(unit)) => match length_text(*inches, unit) {
                        Some(text) => Op { val: crate::write::stylemap::Val::Text(text), ..op },
        if let Some(made) = self.book.as_ref().and_then(|b| b.remainder_cache.get(name)) {
            return Ok(Some(std::sync::Arc::clone(made)));
        }
        let doc = self.doc;
        let Some(odf) = doc.ext.get().map(|d| &d.odf) else { return Ok(None) };
            let mut index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
            let mut bound = crate::write::kept::Bindings::new();
                    crate::write::kept::declare_into(&mut bound, attrs.iter());
        let Some(kept) = at.and_then(|at| odf.styles.get(at)) else { return Ok(None) };
        let mut made = StyleKeep { complete: true, ..StyleKeep::default() };
        // The style's own attributes: its identity is written by the style, and a declaration is no attribute (it binds what the others use).
        let mut own_bound = crate::write::kept::Bindings::new();
        crate::write::kept::declare_into(&mut own_bound, el.attrs.iter());
        for (k, v) in el.attrs.iter() {
            if crate::write::kept::declared_by(k).is_some() || matches!(local(k), "name" | "family" | "parent-style-name") {
                continue;
            }
            self.kept_attribute(&mut made, KeepAt::Own, (k, v), [&own_bound, &bound], &pfx)?;
            Self::bound_rest(&made)?;
        }
            let holder = style_holder(props, [&own_bound, &bound], self.work)?;
                match self.kept_properties(props, text, [&own_bound, &bound], &pfx)? {
                match self.style_element(props, [&own_bound, &bound], &pfx)? {
            let mut holder_bound = crate::write::kept::Bindings::new();
            crate::write::kept::declare_into(&mut holder_bound, props.attrs.iter());
            for (k, v) in props.attrs.iter() {
                if crate::write::kept::declared_by(k).is_some() {
                    None => self.kept_attribute(&mut made, KeepAt::Graphic, (k, v), [&holder_bound, &own_bound, &bound], &pfx)?,
                    RawNode::Element(e) => match self.style_element(e, [&holder_bound, &own_bound, &bound], &pfx)? {
        let made = std::sync::Arc::new(KeptAttrs { attrs: made.attrs, complete: made.complete, rest: made.rest });
        if made.rest.bytes() > super::MOST_KEPT_PER_SHAPE {
        bound: impl IntoIterator<Item = &'a crate::write::kept::Bindings>,
        pfx: &Pfx,
    ) -> Result<(), WriteError> {
        use crate::write::kept::is_qname;
            (pfx.draw.as_str(), crate::write::scan::DRAW_URI),
            (pfx.svg.as_str(), crate::write::scan::SVG_URI),
            (pfx.fo.as_str(), crate::write::scan::FO_URI),
            (pfx.style.as_str(), crate::write::scan::STYLE_URI),
            (pfx.text.as_str(), crate::write::scan::TEXT_URI),
            (crate::ext::names::PREFIX, crate::write::scan::DIACRAFT_URI),
    pub(super) fn style_element<'a>(
        &mut self,
        el: &RawElement,
        bound: impl IntoIterator<Item = &'a crate::write::kept::Bindings> + Clone,
        pfx: &Pfx,
    ) -> Result<Option<String>, WriteError> {
        if !super::super::model::bounded_element(el, super::MOST_KEPT_PER_SHAPE) {
        let Some(free) = crate::write::kept::free_prefixes(el) else { return refuse(crate::write::splice::WORDS_XML_CHAR) };
        self.work.charge_steps(free.steps)?;
        let writer = [
            (pfx.draw.as_str(), crate::write::scan::DRAW_URI),
            (pfx.svg.as_str(), crate::write::scan::SVG_URI),
            (pfx.fo.as_str(), crate::write::scan::FO_URI),
            (pfx.style.as_str(), crate::write::scan::STYLE_URI),
            (pfx.text.as_str(), crate::write::scan::TEXT_URI),
        let estimate = crate::write::model::element_total(el, super::MOST_KEPT_PER_SHAPE).unwrap_or(super::MOST_KEPT_PER_SHAPE);
        match crate::write::kept::element_text(el, &declare) {
    pub(super) fn frame_attrs(
    pub(super) fn ends_attrs(
    pub(super) fn frame_held(&mut self, read: &AsRead, holds_text: bool, mut ops: Vec<Op>) -> Result<Vec<Op>, WriteError> {
    pub(super) fn graphic_style(
        // `draw:style-name=""` names no style: the attribute is written as the file had it, and no style is made for it.
        if held == Some("") && ops.is_empty() && dia.is_empty() && parent.is_none() {
            return Ok(Some(String::new()));
        }
        let held = held.filter(|name| !name.is_empty());
        self.note_markers(&ops);
        let mut attrs = Vec::new();
        let mut name = held.map(str::to_owned);
        // What the file's style kept that no cell reads (the attributes of its graphic properties): made once for the name, and every style made for the shape has it (a clone of it included).
        let kept = match &name {
            Some(held) => self.remainder_of(held)?,
            None => None,
        };
        // Its paragraph and text properties, as this shape's cells say them.
        let properties = match (&name, kept.as_deref()) {
            (Some(held), Some(kept)) => self.style_properties(shape, held, &kept.rest)?,
            _ => Vec::new(),
        };
        // A shape that names a style already made, with the same inputs, names it: no byte is copied for it.
        if let Some(held) = &name
            && self
                .book
                .as_ref()
                .and_then(|b| b.held_inputs.get(held))
                .is_some_and(|(p, o, d, q)| p.as_deref() == parent && *o == ops && d.as_slice() == dia && *q == properties)
        {
            return Ok(Some(held.clone()));
        }
        if let (Some(held), true) = (&name, kept.as_ref().is_none_or(|k| k.complete)) {
            self.work.graphic_remainders_written.insert(held.clone());
        }
        // The attributes a cell writes are the cell's; the others are the kept ones (borrowed: nothing is copied here).
        let rest = kept.as_deref().map(|k| &k.rest);
        let extra: Vec<(Ns, &str, &str)> = kept
            .as_ref()
        // Joined for a style that is made, which charges the copy.
        let joined = properties.concat();
            let text = self.new_style_with(held, parent, &ops, (&extra, rest, &joined), dia, &mut attrs)?;
                    book.held_inputs.insert(held.clone(), (parent.map(str::to_owned), ops.clone(), dia.to_vec(), properties.clone()));
        let text = self.new_style_with(&fresh, parent, &ops, (&extra, rest, &joined), dia, &mut attrs)?;
    pub(super) fn kept_label_is_centered(&mut self, read: &AsRead) -> Result<bool, WriteError> {
    pub(super) fn text_style_element(&mut self) -> Result<(), WriteError> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn head_attrs(
        &self,
        n: &NewShape,
        pfx: &Pfx,
        (graphic, paragraph, layer): (Option<&str>, Option<&str>, Option<&str>),
        z: Option<i64>,
        id: Option<&str>,
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> String {
    pub(super) fn as_read_kind(&mut self, n: &NewShape, kind: Kind) -> Result<(Option<AsRead>, usize, Kind), WriteError> {
            Some(found) if found.object.is_some() && super::objects::object_fits(&found, n) => (Some(found), Kind::Object),
    pub(super) fn plain_text(
        &mut self,
        read: &AsRead,
    ) -> Result<Element, WriteError> {
        let sheet = &*n.shape.sheet;
        // The element is written into the markup: only the elements of a plain shape are.
        if !PLAIN.contains(&read.element.as_str()) {
        if n.shape.name_u.as_deref().is_some_and(super::super::splice::has_bad_char)
            || n.shape.name.as_deref().is_some_and(super::super::splice::has_bad_char)
        {
            return refuse(super::super::splice::WORDS_XML_CHAR);
        }
        let parent = self.parent_of(sheet)?;
        let pose = own::pose_2d(sheet, &n.outer).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
        let (angle, flip) = turn_and_flips(sheet, &pose, n.outer_turn)?;
        let here = own::pose_2d(sheet, &crate::read::Affine::IDENTITY).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
        // A text box that holds more than its text is written unflipped, its flips DiaCraft's data: the frame says the turn alone, and the rebuild is predicted so.
        let data_flips = text_box_keeps_element(read);
        let frame_now = if data_flips {
            let (own_turn, _) = turn_and_flips(sheet, &here, crate::write::own::PageTurn::NONE)?;
            native::Frame::TwoD { cx: here.centre.0, cy: here.centre.1, w: pose.size.0, h: pose.size.1, angle: own_turn, flip: (false, false) }
        } else {
            super::own_frame(sheet, &here, pose.size)?
        let (paragraphs, holds_text, paras, plain, text_native) = self.paragraphs_text(n, pfx)?;
        let look = crate::write::shadow::shown(&self.resolver, &n.at, sheet);
        let (_, mut ops, mut style_names) = super::native_style_as(&look, &[], true, true);
        crate::write::held::graphic_ops_said(&n.shape, &mut ops, &mut style_names);
        let ops = self.in_cell_units(ops, sheet);
        let mut display = crate::write::fx::display_of(sheet, &ops);
        crate::write::shadow::unsay(sheet, &look, &ops, &mut style_names, &mut display);
        let layer_row = read.layer.as_deref().and_then(|name| diff.layers.row_named(name));
            connection: rebuilt_connection(sheet, self.work.model_path) && !self.kept.rows_ride,
            connector: false,
            route: None,
            glued: [false, false],
            text: &plain,
            text_native,
            name: n.shape.name_u.as_deref(),
            layer: layer_row,
            outline: None,
            object: false,
            format: self.format_written(diff, n, &plain, text_native),
        };
        let (tier2, dia) = self.extension_of(n, &native, tc)?;
        let graphic = self.graphic_style((Some(read), &n.shape), ops, &dia, parent.as_deref())?;
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        let element = read.element.as_str();
        let mut tag = format!("<{}:{element}{}", pfx.draw, pfx.declare);
        tag.push_str(&self.head_attrs(n, pfx, (graphic.as_deref(), None, read.layer.as_deref()), z, id, &mut wrote));
        // The frame: a circle or an ellipse given by its centre in that form, any other as its corner, size and transform.
        let by_centre = matches!(element, "circle" | "ellipse") && read.centre.is_some();
        if let (true, Some(centre)) = (by_centre, read.centre.as_deref()) {
            tag.push_str(&self.centre_attrs(read, centre, sheet, &pose, pfx)?);
        } else {
            tag.push_str(&self.frame_attrs(Some(read), (sheet, &pose, angle, flip.1 && !data_flips), pfx, &mut wrote)?);
        }
        tag.push_str(&self.held_text(pfx, &read.outline, &mut Vec::new())?);
        if element == "rect" {
            tag.push_str(&self.held_text(pfx, &read.corner, &mut Vec::new())?);
            "polygon" | "polyline" if !read.unread_outline.is_empty() => {
                if let Some(view_box) = read.view_box.as_deref().filter(|_| !read.unread_outline.contains(&"svg:viewBox")) {
                    tag.push_str(&pfx.attr_checked(Ns::Svg, "viewBox", view_box)?);
                }
            }
            "polygon" | "polyline" => {
                let view_box = read.view_box.as_deref().unwrap_or_default();
                let vb = crate::read::geometry::view_box(view_box)
                let points = crate::write::geometry::points_text(sheet, &vb, element == "polygon").map_err(WriteError::Unsupported)?;
                tag.push_str(&pfx.attr_checked(Ns::Svg, "viewBox", view_box)?);
                tag.push_str(&pfx.attr(Ns::Draw, "points", &points));
            }
            "path" => tag.push_str(&self.held_text(pfx, read.path.as_deref().unwrap_or_default(), &mut Vec::new())?),
            _ => {}
        }
        self.text_style_element()?;
        self.kept_tag(&mut tag, pfx)?;
        self.work.charge_attribute(self.limits)?;
        let tier2_written = (!dia.is_empty()).then(|| std::sync::Arc::new(tier2));
        let body = if element == "frame" {
            format!("<{0}:text-box>{paragraphs}</{0}:text-box>", pfx.draw)
        } else if !holds_text && !read.bare_text {
            String::new()
        } else {
            paragraphs
        };
        let paras = if holds_text || read.bare_text || element == "frame" { paras } else { Vec::new() };
            format!("{tag}>{kept_before}{body}{kept_body}{kept_after}</{}:{element}>", pfx.draw),
        && name != crate::picturetype::INLINE_PART
pub(super) fn image_attrs(shape: &Shape, pfx: &Pfx) -> (String, usize) {
        if !crate::write::kept::is_qname(name) || has_bad_char(value) {
mod tests {
    use super::*;
        let style = crate::write::scan::STYLE_URI;
        assert_eq!(crate::picturetype::INLINE_PART, "office:binary-data");
}
