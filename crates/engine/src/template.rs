//! Built-in templates with per-unit page setups and ordered stencil lists.
//! Files created from a built-in template use the same VSTX reader and writer as external templates.

mod build;
mod catalogue;
mod names;

pub(crate) use build::document;
pub use build::{Built, build, build_variant};
pub use catalogue::{
    BLANK, FEATURED, PageSpec, Seed, Start, TemplateSpec, find, from_import_name, is_path, origin, registered, system_units, templates,
};
pub(crate) use names::set_stencil_names_keeping;
pub use names::{
    DrawingStencils, MAX_NAMES, STENCILS_CHILD, StencilNames, set_stencil_names, stencil_names, stencils_of_drawing, stencils_of_masters,
    stencils_opened_by,
};

/// Shared validation before synchronous built-in creation or an asynchronous template-file read.
pub fn requested_units(params: &serde_json::Value) -> crate::Result<crate::stencil::Units> {
    use crate::stencil::Units;
    match crate::cmd::optional_text(params, "units", "file.new")? {
        None => Ok(system_units()),
        Some("metric") => Ok(Units::Metric),
        Some("us") => Ok(Units::Us),
        Some(_) => Err(crate::error::bad("file.new", "units must be metric or us")),
    }
}

#[cfg(test)]
mod tests;
