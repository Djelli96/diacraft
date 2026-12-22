//! A new one-dimensional shape of a geometry of its own that is glued at no end, written as the polyline or the path it draws ([`crate::write::poly`] says which shapes, and how the
use crate::ext::fingerprint::{Outline, OutlineKind, outline_fp};
use crate::read::names::Ns;
use crate::write::compare::PageDiff;
use crate::write::emit::Pfx;
use crate::write::poly::{Placed, inches};
    #[allow(clippy::too_many_arguments)]
    pub(super) fn poly_text(
        &mut self,
        placed: &Placed,
    ) -> Result<Element, WriteError> {
        let parent = self.parent_of(sheet)?;
        let kept_body = std::mem::take(&mut self.kept.body);
        let kept_before = std::mem::take(&mut self.kept.before);
        let alt = std::mem::take(&mut self.kept.alt);
        let asread = self.kept.read.take();
        // Its text, as a line's is: the characters of `text:p`, and the rest of what a text holds tier 2.
        let (paragraphs, holds_text, read, plain, text_native) = self.paragraphs_sized(n, pfx, asread.is_some())?;
        let (paragraphs, read) =
            if !holds_text && asread.as_ref().is_some_and(|r| !r.bare_text) { (String::new(), Vec::new()) } else { (paragraphs, read) };
        let look = crate::write::shadow::shown(&self.resolver, &n.at, sheet);
        let (_, mut ops, mut style_names) = super::native_style_as(&look, &[], asread.is_some(), true);
        crate::write::held::graphic_ops_said(&n.shape, &mut ops, &mut style_names);
        let ops = if asread.is_some() { self.in_cell_units(ops, sheet) } else { ops };
        let mut display = crate::write::fx::display_of(sheet, &ops);
        crate::write::shadow::unsay(sheet, &look, &ops, &mut style_names, &mut display);
        let layer = diff.layers.of_shape(sheet);
        let (layer_text, layer_row) = match &asread {
            Some(r) => (r.layer.clone(), r.layer.as_deref().and_then(|name| diff.layers.row_named(name))),
            None => (Some(layer.name.clone()), layer.row),
        };
        // The outline the reader will fingerprint of the markup written: the points (or the path's data) and the view box.
        let mut outline = Outline::new(if placed.path { OutlineKind::Path } else { OutlineKind::Points });
        outline.path = Some(&placed.data);
        outline.view_box = Some(&placed.view_box);
        let native = native::Native {
            alt: Some((alt.0.as_str(), alt.1.as_str())),
            frame: native::Frame::Segment,
            style: &style_names,
            display: Some(&display),
            text: &plain,
            text_native,
            format: self.format_written(diff, n, &plain, text_native),
            name: n.shape.name_u.as_deref(),
            layer: layer_row,
            outline: Some(outline_fp(&outline)),
        let (tier2, dia) = self.extension_of(n, &native, tc)?;
        let (graphic, paragraph) = match &asread {
            Some(_) => (self.graphic_style((asread.as_ref(), &n.shape), ops, &dia, parent.as_deref())?, None),
            None => {
                let (graphic, paragraph) = self.new_styles_on(ops, false, &dia, parent.as_deref())?;
                (Some(graphic), Some(paragraph))
            }
        };
        let element = if placed.path { "path" } else { "polyline" };
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        let mut tag = format!("<{0}:{element}{1}", pfx.draw, pfx.declare);
        tag.push_str(&self.head_attrs(n, pfx, (graphic.as_deref(), paragraph.as_deref(), layer_text.as_deref()), z, id, &mut wrote));
        // The box of the outline on the page, as lengths in the document's unit; the view box and the data are whole numbers of hundredths of a millimetre from its corner.
        for (local, hundredths) in [("x", placed.left), ("y", placed.top), ("width", placed.width), ("height", placed.height)] {
            tag.push_str(&pfx.attr(Ns::Svg, local, &self.length(inches(hundredths))?));
            wrote.push((Ns::Svg, super::static_name(local)));
        }
        tag.push_str(&pfx.attr(Ns::Svg, "viewBox", &placed.view_box));
        wrote.push((Ns::Svg, "viewBox"));
        self.work.charge_copy(placed.data.len(), self.limits)?;
        if placed.path {
            tag.push_str(&pfx.attr(Ns::Svg, "d", &placed.data));
            wrote.push((Ns::Svg, "d"));
        } else {
            tag.push_str(&pfx.attr(Ns::Draw, "points", &placed.data));
            wrote.push((Ns::Draw, "points"));
        }
        self.work.charge_attribute(self.limits)?;
        let tier2 = (!dia.is_empty()).then(|| std::sync::Arc::new(tier2));
        self.text_style_element()?;
        self.kept_tag(&mut tag, pfx)?;
        Ok((
            format!("{tag}>{kept_before}{paragraphs}{kept_body}</{}:{element}>", pfx.draw),
            NewWrote { attrs: wrote, paras: read, tier2, ..NewWrote::default() },
        ))
    }
}
