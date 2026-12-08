//! The family of the system, program and website stencils (`/`): COM and OLE, Enterprise Application, Language Level Shapes, Memory
//! Objects, Conceptual Web Site Shapes and Web Site Map Shapes (series 620 to 625, 159 masters). Every figure is DiaCraft's own geometry, written in code from the words of its spec (M18)
//! and drawn by this family's finisher (`look.rs`); the observed facts are in each module's `facts.rs`, its descriptors in its `masters.rs`, and what the catalogue knows of each master in
//! `tables.rs`.
//!
//! * Our rule, and the coordinator's call: Web Site Map Shapes' Java and Java Links are **Applet** and **Applet Links**; the reference's names
//!   are import keys and search words only, so a drawing that names them finds DiaCraft's masters and no listing shows them.
//! * Our rule: each stencil's default Quick Shapes are the masters the reference shows above its divider, in its order; Conceptual Web Site Shapes, whose divider was not
//!   seen, puts Home page, Web page and Page element first.
//! * Our rule: a site map node is a group of five members (the tile, the pictogram, the expander, the marks of an error and a duplicate, and the name) on the layer
//!   "Web Site Map Shapes", with one hyperlink, the four Shape Data rows a site map fills and the fifteen menu rows of the reference's site map feature, shown, hidden and greyed as
//!   observed. Its 38 link forms are hidden masters that drop by id ([`site_map_master`]).

use diacraft_doc::Shape;

use super::family::{Alias, Family};
use super::meta::Units;
use super::{MasterSpec, StencilSpec, names, tree};
use look::{Draw, Sys};

pub(super) mod kit;
pub(super) mod look;
pub(super) mod tables;
pub(super) mod com_ole {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod enterprise {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod language_level {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod memory {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod web_concept {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod masters;
}
pub(super) mod site_map {
    pub(in crate::stencil) mod draw;
    pub(in crate::stencil) mod facts;
    pub(in crate::stencil) mod kinds;
    pub(in crate::stencil) mod masters;
}
#[cfg(test)]
mod tests;

#[allow(unused_imports, reason = "the site map wizard reads it; it lands after the family")]
pub(crate) use site_map::kinds::site_map_master;

static STENCILS: [StencilSpec; 6] = [
    StencilSpec::closed("com-ole", names::in_table(&tables::STENCIL_NAMES, "com-ole"), &tree::SOFTWARE_SOFTWARE, &com_ole::masters::MASTERS).quick(
        &["com-ole.com-object", "com-ole.reference", "com-ole.weak-reference", "com-ole.vtable", "com-ole.interface", "com-ole.process-boundary"],
    ),
    StencilSpec::closed(
        "enterprise-application",
        names::in_table(&tables::STENCIL_NAMES, "enterprise-application"),
        &tree::SOFTWARE_SOFTWARE,
        &enterprise::masters::MASTERS,
    )
    .quick(&[
        "enterprise-application.server",
        "enterprise-application.mainframe",
        "enterprise-application.workstation",
        "enterprise-application.user",
    ]),
    StencilSpec::closed(
        "language-level",
        names::in_table(&tables::STENCIL_NAMES, "language-level"),
        &tree::SOFTWARE_SOFTWARE,
        &language_level::masters::MASTERS,
    )
    .quick(&["language-level.function-subroutine", "language-level.function-with-invocation"]),
    StencilSpec::closed(
        "memory-objects",
        names::in_table(&tables::STENCIL_NAMES, "memory-objects"),
        &tree::SOFTWARE_SOFTWARE,
        &memory::masters::MASTERS,
    )
    .quick(&["memory-objects.3d-stack-top", "memory-objects.3d-stack-middle", "memory-objects.array", "memory-objects.pointer"]),
    StencilSpec::closed(
        "conceptual-web-site",
        names::in_table(&tables::STENCIL_NAMES, "conceptual-web-site"),
        &tree::WEB_DIAGRAM,
        &web_concept::masters::MASTERS,
    )
    .quick(&["conceptual-web-site.home-page", "conceptual-web-site.web-page", "conceptual-web-site.page-element"]),
    StencilSpec::closed("web-site-map", names::in_table(&tables::STENCIL_NAMES, "web-site-map"), &tree::WEB_DIAGRAM, &site_map::masters::MASTERS)
        .quick(&[
            "web-site-map.html",
            "web-site-map.graphic-bitmap",
            "web-site-map.text",
            "web-site-map.style-sheet",
            "web-site-map.script-client-side",
            "web-site-map.script-server-side",
        ]),
];

/// The reference's names of the two renamed masters, found as import keys and search words.
static ALIASES: [Alias; 2] = [Alias::name("Java", "web-site-map.applet"), Alias::name("Java Links", "web-site-map.applet-links")];

/// The observed facts and the drawing function of each stencil.
static FIGURES: [(&[Sys], Draw); 6] = [
    (&com_ole::facts::FACTS, com_ole::draw::draw),
    (&enterprise::facts::FACTS, enterprise::draw::draw),
    (&language_level::facts::FACTS, language_level::draw::draw),
    (&memory::facts::FACTS, memory::draw::draw),
    (&web_concept::facts::FACTS, web_concept::draw::draw),
    (&site_map::facts::FACTS, site_map::draw::draw),
];

/// The facts and the drawing function of master `id`; `None` for a master of another family.
fn figure_of(id: &str) -> Option<(&'static Sys, Draw)> {
    FIGURES.iter().find_map(|(facts, draw)| facts.iter().find(|s| s.facts.id == id).map(|s| (s, *draw)))
}

/// Every master of the family, with its facts, in DiaCraft's order.
#[cfg(test)]
pub(super) fn all() -> impl Iterator<Item = &'static Sys> {
    FIGURES.iter().flat_map(|(facts, _)| facts.iter())
}

/// Draws the figure of a master the family owns over its descriptor's placeholder.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some((sys, draw)) = figure_of(spec.id) {
        look::finish(sys, draw, units, shape);
    }
}

pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    master_names: &tables::MASTER_NAMES,
    series: &[
        ("com-ole", 620),
        ("enterprise-application", 621),
        ("language-level", 622),
        ("memory-objects", 623),
        ("conceptual-web-site", 624),
        ("web-site-map", 625),
    ],
    catalog: &tables::CATALOG,
    aliases: &ALIASES,
    keywords: tables::words,
    finish: Some(finish),
    ..Family::EMPTY
};
