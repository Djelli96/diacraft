//! The automatic text style that says the size and the face that a text has when it states none.

use super::{Editor, Written};
use crate::ext::names::{DEFAULT_FONT_ATTR, DEFAULT_SIZE_ATTR};
use crate::read::values::names::Ns;
use crate::scripts;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::Fam;
use crate::write::{WriteError, splice};

/// A size (the bits of it in inches) and a face, each said for a text that states none.
pub(super) type DefaultRun = (Option<u64>, Option<String>);

impl Editor<'_, '_> {
    /// **The style that says the size `inches` and the face `family` of a text that states none**: `fo:font-size` in points and `style:font-name`, each with DiaCraft's mark that it is no row's
    /// ([`DEFAULT_SIZE_ATTR`], [`DEFAULT_FONT_ATTR`]). LibreOffice takes no size from the default graphic style or from the shape's own styles (measured, 26.8.3.1: it draws such a text at 18 points),
    /// but it takes one from a span. One style for each pair, put into the part once and shared by every text of the save.
    pub(in crate::write) fn default_run_style(&mut self, inches: Option<f64>, family: Option<&str>) -> Result<String, WriteError> {
        let key: DefaultRun = (inches.map(f64::to_bits), family.map(str::to_owned));
        if let Some(name) = self.texts.default_runs.get(&key) {
            return Ok(name.clone());
        }
        let points = inches.map(|inches| (inches * 72.0 * 1000.0).round() / 1000.0);
        if points.is_some_and(|points| !points.is_finite() || points <= 0.0) {
            return Err(WriteError::Unsupported("a text size the file cannot say"));
        }
        let face = family.map(|family| self.face_name(family)).transpose()?;
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new text without the styles of the part"))?;
        let name = book.names.next(Fam::Text);
        let scope =
            book.auto.as_ref().map(|a| a.scope).ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let s = &pfx.style;
        let (mut said, mut marks, mut attrs) = (String::new(), String::new(), Vec::new());
        if let Some(points) = points {
            said.push_str(&pfx.for_each_script("font-size", &format!("{points}pt")));
            marks.push_str(&format!(" diacraft:{DEFAULT_SIZE_ATTR}=\"true\""));
            attrs.extend(scripts::each("font-size"));
        }
        if let Some(face) = &face {
            said.push_str(&format!(" {s}:font-name=\"{}\"", splice::escape_value(face, b'"')));
            marks.push_str(&format!(" diacraft:{DEFAULT_FONT_ATTR}=\"true\""));
            attrs.push((Ns::Style, "font-name"));
        }
        let text = format!(
            "<{s}:style {s}:name=\"{}\" {s}:family=\"text\"{}><{s}:text-properties{said} xmlns:diacraft=\"{}\"{marks}/></{s}:style>",
            splice::escape_value(&name, b'"'),
            pfx.declare,
            diacraft_doc::DIACRAFT_URN,
        );
        self.put_style(text)?;
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new text without the styles of the part"))?;
        book.written.push(Written { name: name.clone(), family: Fam::Text, attrs, prop: 2 });
        self.texts.default_runs.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        self.texts.default_runs.insert(key, name.clone());
        Ok(name)
    }
}
