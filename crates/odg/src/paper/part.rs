//! The places and the sizes of the drawing in one part of a file: which attributes hold them, and the part with each of them changed.
//!
//! **What is a length of the drawing**: the size of a page, and on a page or a master page the place and the size of each shape, its transform, the bends and the path of a connector, the
//! viewpoint of a solid, and the shape's size where a formula names it in hundredths of a millimetre. A page's margins, and every length of a style (letters, lines, paddings, the depth of a
//! solid), are on paper, and the numbers of a view box, of points and of a path in one are shares of the shape's size.

use diacraft_container::xml::scan::{ScanError, Tag, TagKind, scan_tags};
use diacraft_container::{Work, XmlError};

use super::attributes::Attributes;
use super::change::Change;
use super::edits::Edits;
use super::scopes::{Scopes, text};
use crate::read::values::names::Ns;
use crate::{Limits, OdgError};

/// A walk over the tags of a part that gathers the changes of its lengths.
struct Sweep<'p> {
    part: &'p [u8],
    change: Change,
    scopes: Scopes,
    edits: Edits,
    /// The depth of the page or the master page the walk is in.
    page: Option<usize>,
    /// The depth of an element of a page whose content is none of the drawing's: the notes of a presentation, a document in the document.
    apart: Option<usize>,
    /// The name of the page layout the walk is in, with its depth.
    layout: Option<(usize, &'p str)>,
    /// The changes of the sizes of the page layouts, each with the layout's name.
    layouts: Vec<(&'p str, (usize, usize), String)>,
    /// The names of the page layouts that a master page has.
    of_masters: Vec<&'p str>,
    attrs: Attributes<'p>,
}

/// How the value of an attribute is read.
type Value = fn(Change, &str) -> Option<String>;

impl<'p> Sweep<'p> {
    fn tag(&mut self, tag: &Tag<'_>) -> Result<(), XmlError> {
        if tag.kind == TagKind::Close {
            return Ok(());
        }
        for place in [&mut self.page, &mut self.apart] {
            if place.is_some_and(|depth| tag.depth <= depth) {
                *place = None;
            }
        }
        if self.layout.is_some_and(|(depth, _)| tag.depth <= depth) {
            self.layout = None;
        }
        if self.apart.is_some() || !self.attrs.enter(self.part, tag)? {
            return Ok(());
        }
        let attrs = &self.attrs.of_tag;
        self.scopes.enter(self.part, tag.depth, attrs);
        let element = self.scopes.element(tag.name);
        match element {
            (Ns::Style, "page-layout") => self.layout = self.scopes.value(self.part, attrs, (Ns::Style, "name")).map(|name| (tag.depth, name)),
            (Ns::Style, "page-layout-properties") => self.layout_size(),
            (Ns::Style, "master-page") => {
                self.of_masters.extend(self.scopes.value(self.part, attrs, (Ns::Style, "page-layout-name")));
                self.page = Some(tag.depth);
            }
            (Ns::Draw, "page") => self.page = Some(tag.depth),
            (_, "notes") => self.apart = Some(tag.depth),
            (Ns::Office, local) if tag.depth > 0 && local.starts_with("document") => self.apart = Some(tag.depth),
            _ if self.page.is_some() => self.shape(element),
            _ => {}
        }
        Ok(())
    }

    /// The size of a page. The part of a package names the layouts of the master pages after it holds them.
    fn layout_size(&mut self) {
        let Some((_, layout)) = self.layout else { return };
        for attr in &self.attrs.of_tag {
            if matches!(self.scopes.attribute(text(self.part, attr.name)), (Ns::Fo, "page-width" | "page-height"))
                && let Some(size) = self.change.length(text(self.part, attr.value))
            {
                self.layouts.push((layout, attr.value, size));
            }
        }
    }

    /// The lengths of an element of a page.
    fn shape(&mut self, element: (Ns, &str)) {
        // The place of a glue point is a share of its shape, but for one that is told from an edge.
        let shares = element == (Ns::Draw, "glue-point") && self.scopes.value(self.part, &self.attrs.of_tag, (Ns::Draw, "align")).is_none();
        if shares {
            return;
        }
        for attr in &self.attrs.of_tag {
            let name = self.scopes.attribute(text(self.part, attr.name));
            if let Some(value) = length_of(element, name)
                && let Some(made) = value(self.change, text(self.part, attr.value))
            {
                self.edits.put(attr.value, made);
            }
        }
    }

    /// The part changed, `None` for one that holds no length of the drawing.
    fn done(mut self) -> Result<Option<Vec<u8>>, OdgError> {
        self.of_masters.sort_unstable();
        for (layout, span, size) in self.layouts {
            if self.of_masters.binary_search(&layout).is_ok() {
                self.edits.put(span, size);
            }
        }
        self.edits.apply(self.part)
    }
}

/// How the attribute `name` of `element` says a length of the drawing, `None` for one that says none.
fn length_of(element: (Ns, &str), name: (Ns, &str)) -> Option<Value> {
    Some(match name {
        (Ns::Svg, "x" | "y" | "width" | "height" | "x1" | "y1" | "x2" | "y2" | "cx" | "cy" | "r" | "rx" | "ry") => Change::length,
        (Ns::Draw, "corner-radius" | "caption-point-x" | "caption-point-y") => Change::length,
        (Ns::Draw, "line-skew" | "extrusion-viewpoint") => Change::lengths,
        (Ns::Draw, "transform") => Change::transform,
        (Ns::Draw, "formula") => Change::formula,
        (Ns::Svg, "d") if element == (Ns::Draw, "connector") => Change::path,
        (Ns::Svg, "viewBox") if element == (Ns::Draw, "connector") => Change::numbers,
        _ => return None,
    })
}

/// The part `name` of a file, or a flat drawing, with each length of the drawing changed. `None` when that changes nothing.
pub(super) fn rescaled(name: &str, part: &[u8], change: Change, limits: &Limits, work: &mut Work) -> Result<Option<Vec<u8>>, OdgError> {
    let mut sweep = Sweep {
        part,
        change,
        scopes: Scopes::default(),
        edits: Edits::of(part, limits),
        page: None,
        apart: None,
        layout: None,
        layouts: Vec::new(),
        of_masters: Vec::new(),
        attrs: Attributes::new(&limits.container.xml),
    };
    scanned(name, part, limits, work, |tag| sweep.tag(tag))?;
    sweep.done()
}

/// Calls `visit` for each tag of the part `name`.
pub(super) fn scanned(
    name: &str,
    part: &[u8],
    limits: &Limits,
    work: &mut Work,
    visit: impl FnMut(&Tag<'_>) -> Result<(), XmlError>,
) -> Result<(), OdgError> {
    scan_tags(part, &limits.container.xml, work, visit).map_err(|error| {
        let (ScanError::Xml(error) | ScanError::Visit(error)) = error;
        OdgError::Xml { part: name.to_owned(), error }
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/paper/part/tests.rs"]
mod tests;
