//! **The Drawing Aids stencils** (0.2.6): Annotations, Banners, Custom Line Patterns, Custom Patterns - Scaled and - Unscaled, Dimensioning - Engineering, Drawing Tool
//! Shapes, Icon Sets, Symbols and Title Blocks, 306 masters in ten new stencils of the Drawing Aids category, series 720 to 729, and **Dimensioning - Architectural** (series 730), a
//! stencil of its own that lists the engineering definitions where they match and keeps two of its own. The masters follow `/`,
//! drawn by DiaCraft from the words of those descriptions (M18): nothing is traced from another application's drawing.
//!
//! * [`FAMILY`] is the registration of the family: the stencils, names, series, what is known of each master, the search words, the import keys and the finisher.
//! * [`facts`] and [`extra`] hold what each spec records of each master, [`masters`] the descriptors and the catalogue: all three are written by a generator from the specs.
//! * [`build`] is the finisher: it draws a master with the General batch's pen (`family_general::figure`) and the drawing of its stencil, and gives it its words, text format, style,
//!   kind cells and hidden Shape Data.
//! * The drawings and behaviours are our own: [`annotations`], [`banners`], [`patterns`] (the three pattern stencils), [`dims`] (the dimensions that measure themselves), [`tools`] (the
//!   constructions by their ends), [`icons`] (one shape, several icons), [`symbols`] and [`titles`] (title blocks whose fields fill themselves).
//!
//! * Our rule, after a change: a master with the one metric size its spec records has one identity, and a drop on a US page takes the metric size until a tester reads
//!   the US file (each spec's Q1). A master whose spec records a US size too (a census size, or the Room measure of the US templates) has a US identity of that size.
//! * Our rule: a stencil's Quick Shapes are the masters the reference shows above its divider, in the reference's order (S-R1); a stencil with no divider shows DiaCraft's
//!   default, its first masters.
//! * **AIDS-1D-1** (ours): a one-dimensional master is one shape that draws its whole figure; DiaCraft makes no one-dimensional group (a `.odg` file holds none).
//! * Our rule, on the owner's ruling: Dimensioning - Architectural lists the 26 names of the US file in that file's order; 24 are the definitions of
//!   Dimensioning - Engineering (one master, one identity), and Horizontal baseline (1 in on paper) and Room measure (millimetres, its own page default) are its own.

mod annotations;
mod banners;
mod build;
mod dims;
mod extra;
mod facts;
mod icons;
mod looks;
mod masters;
mod patterns;
mod spec;
mod symbols;
mod titles;
mod tools;

use diacraft_doc::{Document, Shape};

use super::family::Family;
use super::family_general::figure::Facts;
use super::{ConnectorLook, LineEnd, MasterSpec, More, Outline, StencilSpec, Units, names, tree};
use spec::Extra;

/// A master that wears nothing of the generic dress: the finisher writes what it holds.
static PLAIN: More = More { dress: None, hidden: false, brings: &[] };

/// The placeholder outline of a figure, which the finisher draws over.
const FIGURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// A line that draws its own figure, whose ends glue as a connector's do and which is not routed.
const LINE: Outline = Outline::Fixed1D { look: ConnectorLook::plain(LineEnd::None, LineEnd::None), paths: &[] };

/// The stencils' display names, in the order of the specs.
const STENCIL_NAMES: [(&str, &str); 11] = [
    ("annotations", "Annotations"),
    ("banners", "Banners"),
    ("line-patterns", "Custom Line Patterns"),
    ("fill-patterns-scaled", "Custom Patterns - Scaled"),
    ("fill-patterns-unscaled", "Custom Patterns - Unscaled"),
    ("dimensioning-engineering", "Dimensioning - Engineering"),
    ("drawing-tools", "Drawing Tool Shapes"),
    ("icon-sets", "Icon Sets"),
    ("symbols", "Symbols"),
    ("title-blocks", "Title Blocks"),
    ("dimensioning-architectural", "Dimensioning - Architectural"),
];

/// The series of the stencils: the band 720 to 749 (`` brief).
const SERIES: [(&str, u16); 11] = [
    ("annotations", 720),
    ("banners", 721),
    ("line-patterns", 722),
    ("fill-patterns-scaled", 723),
    ("fill-patterns-unscaled", 724),
    ("dimensioning-engineering", 725),
    ("drawing-tools", 726),
    ("icon-sets", 727),
    ("symbols", 728),
    ("title-blocks", 729),
    ("dimensioning-architectural", 730),
];

/// A stencil of the Drawing Aids category, with the Quick Shapes its spec names.
const fn stencil(id: &'static str, held: &'static [MasterSpec], quick: Option<&'static [&'static str]>) -> StencilSpec {
    let spec = StencilSpec::closed(id, names::in_table(&STENCIL_NAMES, id), &tree::DRAWING_AIDS, held);
    match quick {
        Some(list) => spec.quick(list),
        None => spec,
    }
}

/// The eleven stencils.
static STENCILS: [StencilSpec; 11] = [
    stencil("annotations", &masters::ANNOTATIONS, masters::ANNOTATIONS_QUICK),
    stencil("banners", &masters::BANNERS, masters::BANNERS_QUICK),
    stencil("line-patterns", &masters::LINE_PATTERNS, masters::LINE_PATTERNS_QUICK),
    stencil("fill-patterns-scaled", &masters::FILL_SCALED, masters::FILL_SCALED_QUICK),
    stencil("fill-patterns-unscaled", &masters::FILL_UNSCALED, masters::FILL_UNSCALED_QUICK),
    stencil("dimensioning-engineering", &masters::DIM_ENGINEERING, masters::DIM_ENGINEERING_QUICK),
    stencil("drawing-tools", &masters::DRAWING_TOOLS, masters::DRAWING_TOOLS_QUICK),
    stencil("icon-sets", &masters::ICON_SETS, masters::ICON_SETS_QUICK),
    stencil("symbols", &masters::SYMBOLS, masters::SYMBOLS_QUICK),
    stencil("title-blocks", &masters::TITLE_BLOCKS, masters::TITLE_BLOCKS_QUICK),
    stencil("dimensioning-architectural", &masters::DIM_ARCHITECTURAL, masters::DIM_ENGINEERING_QUICK_ARCHITECTURAL)
        .members(&masters::DIM_ARCHITECTURAL_MEMBERS),
];

/// A drawing function of a stencil: draws the master `facts` names on the figure.
type Draw = fn(&MasterSpec, &'static Facts, &'static Extra, Units, &mut build::Figure);

/// The facts, the extra fields and the drawing of each stencil, by series.
static TABLES: [(u16, &[Facts], &[Extra], Draw); 11] = [
    (720, &facts::ANNOTATIONS, &extra::ANNOTATIONS, annotations::draw),
    (721, &facts::BANNERS, &extra::BANNERS, banners::draw),
    (722, &facts::LINE_PATTERNS, &extra::LINE_PATTERNS, patterns::draw_line),
    (723, &facts::FILL_SCALED, &extra::FILL_SCALED, patterns::draw_fill),
    (724, &facts::FILL_UNSCALED, &extra::FILL_UNSCALED, patterns::draw_fill),
    (725, &facts::DIM_ENGINEERING, &extra::DIM_ENGINEERING, dims::draw),
    (726, &facts::DRAWING_TOOLS, &extra::DRAWING_TOOLS, tools::draw),
    (727, &facts::ICON_SETS, &extra::ICON_SETS, icons::draw),
    (728, &facts::SYMBOLS, &extra::SYMBOLS, symbols::draw),
    (729, &facts::TITLE_BLOCKS, &extra::TITLE_BLOCKS, titles::draw),
    (730, &facts::DIM_ARCHITECTURAL, &extra::DIM_ARCHITECTURAL, dims::draw),
];

/// What the specs record of the master `spec` describes, and the drawing of its stencil; `None` for any other family's master.
fn entry_of(spec: &MasterSpec) -> Option<(&'static Facts, &'static Extra, Draw)> {
    let (series, at) = spec.identity;
    let (_, facts, extra, draw) = TABLES.iter().find(|(s, ..)| *s == series)?;
    let place = usize::from(at.checked_sub(1)?);
    let found = facts.get(place).filter(|f| f.id == spec.id)?;
    Some((found, extra.get(place)?, *draw))
}

/// The finisher of the family: what a master's shape holds besides the generic build ([`build`]).
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some((facts, extra, draw)) = entry_of(spec) {
        build::finish(spec, facts, extra, draw, units, shape);
    }
}

/// The search words DiaCraft adds to a master of this family (field M1), by its id.
fn keywords(id: &str) -> &'static str {
    masters::WORDS.iter().find(|(known, _)| *known == id).map_or("", |(_, words)| words)
}

/// The registration of the family: its stencils follow the earlier ones in More Shapes, under Drawing Aids.
pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &masters::NAMES,
    series: &SERIES,
    catalog: &masters::CATALOG,
    aliases: &masters::ALIASES,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

/// Whether the master `id` is one of this family's (its stencils' ids are its first part): the family's own tests hold its sizes and identities.
#[cfg(test)]
pub(crate) fn owns(id: &str) -> bool {
    id.split_once('.').is_some_and(|(stencil, _)| STENCIL_NAMES.iter().any(|(known, _)| *known == stencil))
}

/// The family's mark of no size, as its source gives it: Centerline, 0 by 0 (M5).
#[cfg(test)]
pub(crate) fn sizeless(id: &str) -> bool {
    id == "dimensioning-engineering.centerline"
}

/// Whether the master a shape of a drawing comes from is one of this family's (its stencil, by the identity the drawing holds).
fn ours(doc: &Document, shape: &Shape) -> bool {
    let stencil =
        shape.master.and_then(|m| doc.master(m)).and_then(|m| m.raw.get("BaseID").or(m.unique_id.as_deref()).and_then(super::stencil_of_guid));
    stencil.is_some_and(|id| STENCIL_NAMES.iter().any(|(known, _)| *known == id))
}

/// Our rule: the fields of a master of the family (a dimension's length, a Room measure, a title block's date, page or scale) show what they work out
/// to where the shape lands, in the drop's own edit, and again when the page's drawing scale or units change ([`refresh_page`]): a field reads its page, which no cell of the shape
/// changes. A refresh that cannot be made leaves the text as it was.
pub(crate) fn on_drop(doc: &mut Document, page: u32, id: u32, spec: &MasterSpec, now: Option<i64>) {
    // The master is read first: a drop of any other family's master looks at nothing of the page.
    if entry_of(spec).is_none() {
        return;
    }
    let Some(at) = doc.find_shape(diacraft_doc::Owner::Page(page), id) else { return };
    let members = doc.shape(&at).map_or(0, |shape| shape.children.len());
    // The fields that read the clock or the file take their formula on the shape that shows them, the last member.
    if let Some(last) = members.checked_sub(1) {
        let mut path = at.path.clone();
        path.push(u32::try_from(last).unwrap_or(u32::MAX));
        if let Some(member) = crate::draw::shape_mut(doc, page, &path) {
            for (_, ix, formula) in titles::LIVE.iter().filter(|(master, ..)| *master == spec.id) {
                let addr = diacraft_doc::CellAddr::in_row("Field", None, diacraft_doc::RowKey::Ix(*ix), "Value");
                let cell = diacraft_doc::Cell::with_formula(formula, Some(diacraft_doc::Value::from_text(""))).with_unit("STR");
                // A drawing that deleted the row leaves it as it is: the refresh below then leaves the text as it was.
                if let Err(why) = std::sync::Arc::make_mut(&mut member.sheet).set_cell(&addr, cell) {
                    log::warn!("a title block's field at {addr:?} was refused: {why}");
                }
            }
        }
    }
    let refs: Vec<diacraft_doc::ShapeRef> = std::iter::once(at.clone())
        .chain((0..members).map(|k| {
            let mut path = at.path.clone();
            path.push(u32::try_from(k).unwrap_or(u32::MAX));
            diacraft_doc::ShapeRef { owner: at.owner, path }
        }))
        .collect();
    let env = crate::draw::fields::Env::new(now, None);
    let _ = crate::draw::fields::refresh(doc, crate::draw::fields::Scope::Refs(page, &refs), &env, false);
}

/// [`on_drop`]'s refresh for every shape of the family on `page`: after a change of the page's scale or units, or of its dimension defaults. **A shape of the family inside a
/// group is found too**, the walk going into the members (bounded as the other page walks are).
pub(crate) fn refresh_page(doc: &mut Document, page: u32) {
    let Some(held) = doc.page(page) else { return };
    // The page's fields are worked out where it holds a shape of the family (a title block's are on its members, which a refresh of the page reaches). The walk visits every shape
    // of the page, as a page's shape list and `MAX_SHAPE_DEPTH` bound it, so that a shape past a long run of others is found too.
    let found = {
        let mut found = false;
        let mut stack: Vec<(&diacraft_doc::ShapeList, usize)> = vec![(&held.shapes, 1)];
        'walk: while let Some((list, depth)) = stack.pop() {
            for shape in list.iter() {
                if ours(doc, shape) {
                    found = true;
                    break 'walk;
                }
                if depth < diacraft_doc::MAX_SHAPE_DEPTH && !shape.children.is_empty() {
                    stack.push((&shape.children, depth + 1));
                }
            }
        }
        found
    };
    if found {
        let _ = crate::draw::fields::refresh(doc, crate::draw::fields::Scope::Page(page), &crate::draw::fields::Env::none(), false);
    }
}

#[cfg(test)]
mod tests;
