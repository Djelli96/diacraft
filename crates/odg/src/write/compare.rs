//! What the model changed since it was read, without a byte of the file: the model as it is against the model as the file reads (the
//! baseline), page by page and shape by shape (the design's "Source trees and baseline").
//!
//! **The two models are matched by the element each shape came from, not by `ID`.** The index the caller holds maps a shape of the model as it
//! is to the ordinal of its element in the file (`ShapeIndex`), and reading the file again maps the baseline's shapes to the same ordinals; so a
//! second save, whose model keeps the `ID`s of the first while the file's elements were renumbered by a delete, matches each shape to the shape
//! of the file it is. A shape of the model that the index does not know is a new shape, which a later task writes (a refusal here); a shape of
//! the baseline that no shape of the model matches is deleted.
//!
//! **What is compared**, for each pair: everything but the pose cells ([`own::rest_same`]), and a difference is a change the writer does not
//! yet write and refuses, by the words of its family; then the pose, worked out on the page through every group around the shape (a group moved
//! moves its members); then, for a connector, its route (`Geometry` section 0). The page's own fields, the page's connections and the
//! document's other parts must be the same too. A shape that no cell of its own or of a group around it changed costs one comparison and no
//! arithmetic.
//!
//! **Order.** The shapes of a level (a page, or a group) are compared in the order of the model, which is drawing order: the same shapes in
//! another order is a reorder, found by comparing the two lists restricted to the shapes they share.
use super::own::{self, Frame, PageTurn, Pose};
use super::route::{self, Route};
use super::stylemap::{CellVal, PAGE_CELLS, PageEdit, StyleEdit};
use super::{WriteError, WriteWork};
use crate::read::Affine;
use crate::read::units::LenUnit;

    /// What the shape of the file kept as children: the solids of a 3-D scene, which its turn is fitted to (`write::scene_turn`).
        [self.turn, self.was_turn].iter().any(|t| super::own::wrap_turn(*t).abs() > 1e-9)
    }
}

    pub text: Option<super::text::TextEdit>,
    pub alt: Option<super::alt::AltEdit>,
    pub extrusion: Option<super::extrude::ExtrusionEdit>,
    /// The cells the shape shows an extrusion by, and showed when the file was read or saved: its own sheet, or what its theme, master or style sheet give it ([`super::WriteOptions::shown_effects`]).
    pub now: Vec<super::geometry::GluePoint>,
    pub was: Vec<super::geometry::GluePoint>,
    /// The shape's size, turn and mirrors in the model, with the box of a plain frame: where its glue point elements are written, in the page's axes for a shape that is turned or mirrored,
    /// as LibreOffice places them ([`super::geometry::GlueFrame`]). The box is the one of a custom shape or a rectangle; the writer of the elements judges the shape's own.
    /// `None` for a shape whose width or height is no length above 0: no element is written for it.
    pub frame: Option<super::geometry::GlueFrame>,
/// The glue points to write for a shape of the file whose connection rows the model changed: `None` for a shape whose rows are the file's (the same number of rows, each with the same
/// `X`, `Y`, `DirX` and `DirY`), or whose rows cannot be written as glue points ([`super::geometry::glue_points_of`]). The rows are compared as cells, not as shares of the frame: a resize
    let frame_of = |sheet: &diacraft_doc::Sheet, turn: super::own::PageTurn| {
        if sheet.cell("BeginX").is_some() {
            super::geometry::GlueFrame::of_line(sheet, turn)
        } else {
            super::geometry::GlueFrame::on_page(sheet, turn, crate::read::Boxed::Frame)
    let now = super::geometry::glue_points_of(&model.sheet)?;
    let was = super::geometry::glue_points_of(&file.sheet).unwrap_or_default();
/// * those of a custom shape, a rectangle, an ellipse or a circle, whose elements are written again for the pose ([`super::glue`]), when the rows leave a gap, so that no element is written
///   ([`super::geometry::glue_points_of`]), or when a row's way out is no direction along the page's axes, which is written `auto` and reads as none (the ways out).
    let Ok(read) = super::shapes::AsRead::of(b) else { return false };
    let frame = |sheet: &diacraft_doc::Sheet, turn: Option<PageTurn>| {
        super::geometry::GlueFrame::on_page(sheet, turn.unwrap_or(PageTurn::NONE), crate::read::Boxed::Frame)
pub(super) struct PoseWas {
    pub angle: f64,
    pub flip: (bool, bool),
    pub size: (f64, f64),
}

pub(super) fn rows_ride(sheet: &diacraft_doc::Sheet, element: &str, was: PoseWas, now: &super::geometry::GlueFrame, steps: &mut u64) -> bool {
    let Some(points) = super::geometry::glue_points_of(sheet) else { return true };
/// ([`super::geometry::GlueFrame`]) and writes the elements of the rows it adds at the shape's turn; but a turn made in the session leaves the elements the file held where
/// Whether an element is one whose standard glue points LibreOffice puts on the box its outline takes up on the page.
pub(super) fn is_outline(element: &str) -> bool {
pub(super) fn off_the_quarter_turns(angle: f64) -> bool {
pub(super) fn turn_or_flips_changed(was: (f64, (bool, bool)), now: (f64, (bool, bool))) -> bool {
pub(super) enum NamedPoint {
pub(super) fn standard_point_moves(point: NamedPoint) -> bool {
    pub layers: super::layers::PageLayers,
    /// The frames of the groups of the page whose frame is not the box of their members and that the file keeps (and the owner's Q36 (a), `groups::kept_frames`): a package in the
    pub kept_frames: HashMap<u32, super::groups::KeptFrame>,
    pub layer_flags: Vec<super::layers::NewLayer>,
    /// The page's comments as a save writes them, when they are not what the file's annotations read as (`comments.rs`).
    pub comments: Option<super::comments::CommentEdit>,
    /// writing before this one found the file would number otherwise than the model does ([`super::named`]). A shape of the file that holds its number already is in the set all the same: its style is left as it is.
    pub regroup: Option<super::regroup::Tree>,
}

    /// The group as the model has it (its layer, its own text and sheet), and the figure the caller resolved for it ([`super::WriteOptions::group_figures`]), when it did.
    pub face: super::groups::Face,
    pub structure: super::structure::Structure,
    pub styles: super::newstyles::Plan,
    /// The layers of the model's pages that no page of the file reads, which the save adds to the document's layer set of `styles.xml` (`layers::new_layers`).
    pub new_layers: Vec<super::layers::NewLayer>,
    pub layer_flags: Vec<super::layers::NewLayer>,
    /// The pages' master pages and layouts as the save leaves them, with what it does to the master pages of background pages (`pages.rs`, `backgrounds.rs`).
    pub pages_plan: super::pages::PagesPlan,
pub(super) enum Home {
/// The page's unit: the unit its width cell was read in.
pub(super) fn page_unit(page: &Page) -> LenUnit {
/// the group around it, so a shape that was not moved is off the file's by that much once its frame is another. A length is held to [`super::groups::tolerance`], a turn to a hundred millionth.
    off.is_finite() && off <= super::groups::tolerance(a.abs().max(b.abs()))
    places: &'a super::shadow::Places,
    resolver: &'a diacraft_doc::Resolver<'a>,
}

    let palette = |index: i64| pair.fills.palette(index);
    let (style, text, geo, delta, alt) = match own::shape_change(b, d, connector, &palette, &mut work.cells_compared, &mut work.memory_room) {
        own::ShapeChange::Same => (None, None, None, None, None),
        own::ShapeChange::Edit { style, text, geo, delta, alt } => (style, text, geo, delta, alt),
    // A fill colour set, or a gradient turned off, states `draw:fill` as the model's fill pattern says (class F4).
    let style = style.map(|mut edit| {
    });
    // **A changed shadow is written as the shape shows it now**, after its master, its style sheet and its page's default. A group's shadow is not the element's.
    let shadow = d.kind != ShapeType::Group && super::shadow::differs(&b.sheet, &d.sheet);
            let shown = super::shadow::shown(pair.resolver, &at, &d.sheet);
            let mut edit = style.unwrap_or_default();
            super::shadow::edit(&b.sheet, &shown, &mut edit);
            (!edit.is_empty()).then_some(edit)
        }
        None => style,
    };
    let group = d.kind == ShapeType::Group;
    if group && delta.as_ref().is_some_and(|d| super::groups::frame_cell_edited(&b.sheet, d, pair.moved)) {
    let delta = if group { None } else { delta };
    let geo = if group { geo.filter(|g| !g.modifiers.is_empty()).map(|g| own::GeoEdit { outline: false, ..g }) } else { geo };
    let custom = || super::shapes::AsRead::of(b).is_ok_and(|read| read.element == "custom-shape");
    // (A line with no end is written by where it stands on the page, which is not asked here: its rows ride, as any the path does not give back. An outline the save cannot write is refused there.)
    let delta = if geo.as_ref().is_some_and(|g| g.outline) && custom() && !super::geometry::file_outline(&d.sheet).is_ok_and(|(_, reader)| reader) {
    };
    // **The flips of a line or a connector are not written** (its ends say where it is): a change of them rides in DiaCraft's data, which the reader gives back (the bullet on flips, item 4).
    let delta = if one_d { with_segment_flips(&b.sheet, &d.sheet, delta) } else { delta };
    let ends_moved = ends_moved(pair, &frame);
    let fixed_unglued = pair.glue.iter().any(|end| matches!(end, Some(None)))
        && b.sheet.cell("ShapeRouteStyle").and_then(|c| c.value.as_ref()?.number()) == Some(16.0);
    let glue_rows = if group || (one_d && connector) {
    };
    let delta = if !group && !one_d && connection_rows_ride(pair, &mut work.cells_compared) {
                carried.sections.push(std::sync::Arc::clone(section));
            }
        }
        Some(carried)
    } else {
        delta
    };
    let shown = work.shown.get(&key).map_or_else(|| std::sync::Arc::clone(&d.sheet), std::sync::Arc::clone);
    let shown_before = work.shown_before.get(&key).map_or_else(|| std::sync::Arc::clone(&b.sheet), std::sync::Arc::clone);
    let extrusion = (!one_d && !group).then(|| super::extrude::edit_of((&b.sheet, &shown_before), (&d.sheet, &shown))).flatten();
    let delta = super::extrude::with_sides(delta, extrusion, b, d);
    if matches!(frame, FrameChange::None)
        && route.is_none()
        && style.is_none()
        && text.is_none()
        && geo.is_none()
        && delta.is_none()
        && alt.is_none()
        && glue_rows.is_none()
        && !fixed_unglued
        && onto.is_empty()
        && matches!(extrusion, None | Some(super::extrude::ExtrusionEdit::Viewpoint))
    {
        return Ok(None);
    }
    let copy_edit = pair.copy && (delta.is_some() || style.is_some() || text.is_some());
    let turned_in_data = flip.as_ref().is_some_and(Flip::turned) && super::shapes::AsRead::of(b).is_ok_and(|read| read.turns_in_data());
    let flipped = flip.as_ref().is_some_and(Flip::changed) || turned_in_data;
    // An extrusion written from values the shape takes from elsewhere gives it data, for the record.
    let recorded = inherited && extrusion.is_some();
    let mut tier2 =
        (delta.is_some() || pair.in_file || copy_edit || flipped || pair.stamp || shadow || recorded || !onto.is_empty()).then(|| own::Tier2Edit {
            id: pair.doc.id,
            copy: pair.copy,
            model: std::sync::Arc::new(d.clone()),
            outline: own::OutlineWrite::of(geo.as_ref()),
            retext: text.is_some(),
            stamp: pair.stamp,
            extruded: Vec::new(),
            record: None,
            shadow,
        });
    Ok(Some(ShapeDiff {
        ord: pair.doc.ord,
        id: pair.doc.id,
        one_d,
        connector,
        group,
        frame,
        route,
        file_route,
        style,
        text,
        geo,
        alt,
        tier2,
        turned_glue: None,
        layer: None,
        sheet: std::sync::Arc::clone(&d.sheet),
        outer: pair.doc.outer,
        glue_rows,
        flip,
        extrusion,
        shown,
        shown_before,
        inherited,
    }))
            let frame = super::geometry::GlueFrame::on_page(d, pair.doc.own_turn.unwrap_or(PageTurn::NONE), crate::read::Boxed::Frame);
            Some(PointsEdit { now: super::geometry::glue_points_of(d)?, was: Vec::new(), frame: Some(frame?), moved: true })
struct ConnectsFrom<'a>(Option<HashMap<u32, Vec<&'a Connect>>>);

impl<'a> ConnectsFrom<'a> {
    /// What the model glues each end of the 1-D shape `shape` to, with the places the ends are drawn at on the page through `outer`: what DiaCraft's data may carry of its glue is held to it
    /// An end with no place is left out. The connections of the page are looked at once, and those of the shape counted.
    fn glue_of(&mut self, page: &'a Page, shape: &Shape, outer: &Affine, work: &mut WriteWork) -> Result<Vec<Glue>, WriteError> {
    document: &'a Document,
/// **The corners are the same whatever the page's height does**: the file's path is a fixed distance from the page's top, and a save that changes the height shifts every
/// path it keeps by the change (`plan.rs`, `apply_shape`), so the corners, which are measured from the page's bottom, are where they were. (Before
/// the path stayed where it was, and the corners were raised by the page's growth, the blocker.) The page's width needs no care
/// either: `svg:x` is from the left edge.
        && (if flat { super::newstyles::styles_same(doc, base) } else { super::newstyles::plan(doc, base, file, steps, model_path).is_ok() })
        && (custom == &base.custom || custom.iter().map(super::model::meta::odf_custom).eq(base.custom.iter().map(super::model::meta::odf_custom)))
}

/// The page's fields besides its shapes and its connections.
#[cfg(test)]
/// The model's changes since it was read: `doc` against `base`, matched through `held` (the index the caller holds) and `fresh` (the index
/// reading the file again gives). The document's other fields, each page's, and the pages in the same order are compared first.
        if !flat && let Err(words) = super::newstyles::plan(doc, base, &work.file_styles, &mut work.cells_compared, work.model_path) {
    // Only a page whose rows are not the very rows its markup gives it can hold such a layer: a save that changed no page's layers looks at none of them (the cost).
    if !flat {
            super::layers::names_of(work.new_page_layers.clone().as_deref(), &mut declared, work)?;
            for section in work.file_layers.clone().iter().flatten() {
                super::layers::names_of(Some(section), &mut declared, work)?;
            }
            diff.new_layers = super::layers::new_layers(&changed, &declared, work)?;
                diff.layer_flags = super::layers::reflagged(&reading, work.new_page_layers.clone().as_deref(), work)?;
            }
        }
    }
    let fills = Fills::new(doc);
    // The comments of the model and of the file, by the page each is on, once.
    let (doc_comments, base_comments) = (super::comments::ByPage::of(&doc.comments, work)?, super::comments::ByPage::of(&base.comments, work)?);
    let mut added = 0usize;
    for (at, d) in doc.pages.iter().enumerate() {
        let Some(h) = diff.structure.matched.get(at).copied().flatten() else {
            // A page the file lacks: compared with a page of its own with no shapes, so that every shape of it is a new shape, written with the page. A background page is a master page, which has
            // no element among the pages.
                added += 1;
                PageSource::Page(diff.structure.elements.saturating_add(added - 1))
            let mut page = compare_page(&fills, at, (d, &blank), (&none, &none), &none, (None, markup, &diff.new_layers), limits, work)?;
            let ties = super::comments::Ties { held: &none, fresh: &none, new: &new_ids, deleted: &[], restructured: true };
            (page.comments, page.tied) = super::comments::edit_for(&doc_comments, d.id, &base_comments, None, &ties, work)?;
            diff.pages.push(page);
            continue;
        };
        let Some(b) = base.pages.get(h) else { return Err(WriteError::Mismatch("the index does not hold the pages of the drawing")) };
        let (Some(held_page), Some(fresh_page)) = (held.page(h), fresh.page(h)) else {
        let b: &Page = saved.map_or(&**b, |p| &**p);
        if !page_fields_carried(d, b, flat, &mut work.cells_compared) {
        let added: &[super::layers::NewLayer] = if fresh_page.own_layers() { &[] } else { &diff.new_layers };
        // A page with a layer set of its own has the flags the model changed written in that set, as the document's set has: its own rows against what it had.
        let own_flags = match (fresh_page.own_layers() && !flat, d.sheet.section(&diacraft_doc::SectionKey::new("Layer", None))) {
            (true, Some(section)) if !markup.as_ref().is_some_and(|m| std::sync::Arc::ptr_eq(m, section) || **m == **section) => {
                super::layers::reflagged(&[(&**section, read_layers(base, held, h))], markup.as_deref(), work)?
            }
            _ => Vec::new(),
        };
        let mut page = compare_page(&fills, at, (d, b), indexes, fresh_page, (size, markup, added), limits, work)?;
        // A flat drawing has no document file to keep a group's `ID` in.
        if flat && !page.stamped_groups.is_empty() {
        let ties = super::comments::Ties { held: held_page, fresh: fresh_page, new: &new_ids, deleted: &page.deleted, restructured };
        (page.comments, page.tied) = super::comments::edit_for(&doc_comments, d.id, &base_comments, Some(base_page_id), &ties, work)?;
        diff.pages.push(page);
    }
pub(super) fn page_as_new(
    doc: &Document,
    at: usize,
    page: &Page,
    new_layers: &[super::layers::NewLayer],
    let mut diff = compare_page(&fills, at, (page, &blank), (&none, &none), &none, (None, markup, new_layers), limits, work)?;
    diff.held_at = None;
    Ok(diff)
}

/// The `Layer` section the page `h` of the file had when the drawing was read, DiaCraft's data included: the model a save made or changed the page with, when one did (Ruling
///), else the baseline's page.
    super::stylemap::page_ops(&changes).map_err(WriteError::Unsupported)?;
#[allow(clippy::too_many_arguments)]
fn compare_page(
    fills: &Fills<'_>,
    at: usize,
    (doc, base): (&Page, &Page),
    indexes: (&PageShapes, &PageShapes),
    tier2_in_file: &PageShapes,
    (size, markup, added): (Option<PageEdit>, Option<std::sync::Arc<diacraft_doc::Section>>, &[super::layers::NewLayer]),
    limits: &Limits,
    let height_was =
        base.sheet.cell("PageHeight").and_then(|c| c.value.as_ref()?.number()).ok_or(WriteError::Unsupported("a page with no height"))?;
    let height = size.as_ref().map_or(height_was, |s| s.height_now);
    let mut page = PageDiff {
        page_at: at,
        held_at: None,
        source: indexes.1.source,
        height,
        width: doc.sheet.cell("PageWidth").and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0),
        height_was,
        size,
        unit: page_unit(base),
        elements: indexes.1.elements(),
        layers: super::layers::PageLayers::default(),
    let replaced = replaced_groups(doc, base, indexes.0, limits, work)?;
    let nodes = nodes_of(doc, base, indexes, &replaced, limits, work)?;
    page.deleted = deleted(&nodes);
    page.levels = levels(&nodes);
    page.new = news_of(doc, indexes.0, &replaced)?;
        page.layers = super::layers::PageLayers::of(markup.as_deref(), &doc.sheet, added, work)?;
    }
    let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
    (page.glue, page.new_connects) = glue_edits(doc, base, indexes, &page.deleted, &new_ids, work)?;
        work.moved_pages.insert(at);
    }
    if regrouped {
        page.regroup = Some(super::regroup::Tree::of(doc, indexes.0, &replaced, &page.new, work)?);
    }
    page.stamped = super::named::wanted_of_new(&page, work, limits)?;
    page.stamped.extend(work.stamps.range((at, 0)..=(at, u32::MAX)).map(|(_, id)| *id));
    // The shapes of the file only: a new shape is given its number when it is written, and a shape the model deleted is no shape.
    page.stamped
        .retain(|id| !new_ids.contains(id) && indexes.0.ordinal(*id).is_some() && !page.deleted.contains(&indexes.0.ordinal(*id).unwrap_or(0)));
    let mut connects_from = ConnectsFrom::default();
    let new_one_d = new_one_d_targets(&page, work)?;
    let copies: HashSet<u32> = tier2_in_file.copies().iter().copied().collect();
    let mut changed_own = vec![false; nodes.doc.len()];
    let mut changed_above = vec![false; nodes.doc.len()];
    // The rows each shape has connectors glued to, by `ID`: made from the page's connections the first time a turned shape asks.
    let mut glued_rows: Option<HashMap<u32, Vec<u32>>> = None;
    // The page's layers, made for a page that gains a shape, and else when a shape of the file is put on a layer the save declares.
    let mut layers_made = !page.new.is_empty();
    // Where the shapes of the page are, found when a changed shadow first asks.
    let places = super::shadow::Places::default();
    let resolver = diacraft_doc::Resolver::new(fills.document);
        let in_file = tier2_in_file.has_tier2(b.id);
            Some(connects_from.glue_of(doc, d.shape, &d.outer, work)?)
        } else {
            None
        };
        let pair = Pair {
            base: b,
            doc: d,
            fills,
            new_one_d: &new_one_d,
            glue_now,
            stale: tier2_in_file.stale(b.id),
            natives: tier2_in_file.natives(b.id),
            held: indexes.0,
            remeasured: moved[i] || (regrouped && changed_above[i]),
            page: doc,
            places: &places,
            resolver: &resolver,
            work.stamped_groups.insert((doc.id, d.id));
        }
        if let Some(mut change) = classify(&pair, work)? {
                        ["Angle", "FlipX", "FlipY"]
                            .into_iter()
                            .filter_map(|name| edit.delta.cells.get_key_value(name))
                            .map(|(n, c)| (n.clone(), c.clone())),
            if (d.parent.is_some() || d.home == Home::New)
                && change.tier2.as_ref().is_some_and(|t| crate::ext::member_positions::any_formula(&t.delta.cells))
                change.turned_glue = turned_glue(doc, &pair, &mut glued_rows, work);
            }
            // **Plan **: a shape of the file that the model put on a layer the save itself declares gets its `draw:layer` written, so that another
            // program shows it on that layer; every other shape of the file keeps the layer it named. A group (`draw:g`) has no `draw:layer`.
            if !added.is_empty() && !change.group && !own::one_cell_same(&b.shape.sheet, &d.shape.sheet, "LayerMember") {
                if !layers_made {
                    page.layers = super::layers::PageLayers::of(markup.as_deref(), &doc.sheet, added, work)?;
                    layers_made = true;
                }
                let layer = page.layers.of_shape(&d.shape.sheet);
                work.order_steps = work.order_steps.saturating_add(added.len() as u64);
                if added.iter().any(|l| l.name == layer.name) {
            if let Some(edit) = face_edit(&figured, (indexes.1.face_of_group(d.ord), work.figures.get(&(doc.id, d.id)).cloned()), work)? {
                page.faces.push(edit);
            }
        }
    }
    page.renumber = renumbered(doc, indexes.0, &page.shapes, &page.glue, &new_ids, work)?;
        page.layers = super::layers::PageLayers::of(markup.as_deref(), &doc.sheet, added, work)?;
    }
    let changes = Changes { own: &changed_own, deleted: &page.deleted, new: &page.new, moved: regrouped };
    page.unkept = unkept_in_file(&nodes, &changes, (page.page_at, tier2_in_file), (&figures, doc.id), work);
    if !page.unkept.is_empty() || page.new.iter().any(|n| !n.shape.children.is_empty()) {
        page.glued_to_groups = glued_to_groups(doc, &nodes, &page.new);
        page.kept_frames = super::groups::kept_frames(doc, &mut work.order_steps);
    }
fn side_id_changed(held: &PageShapes, (now, page): (&super::GroupSides, u32), group: u32, row: u32) -> Option<u32> {
    let at = usize::try_from(row).ok()?;
    let fixed = || super::shapes::glue_id(row, false);
    let now = super::groups::face_of(d, figure.as_deref());
    if file.is_none() && now.is_none() && super::groups::words_of(d, figure.as_deref()).is_none() {
    if now.is_none() && super::groups::words_of(d, figure.as_deref()).is_some() {
        return Err(WriteError::Unsupported(super::groups::WORDS_GROUP_TEXT_NO_FACE));
    let outline_turned = standard && off_axes && super::shapes::AsRead::of(pair.base.shape).is_ok_and(|read| is_outline(&read.element));
/// frame), as for a new group ([`super::groups::spans_inside`]); a group whose frame or whose members' are not numbers is no group to tell of (the comparison refuses what it
    (figures, page_id): (&super::GroupFigures, u32),
    work: &mut WriteWork,
) -> Vec<u32> {
    use super::groups::{Span, extent, frame_is_box};
    let moves = changes.moved;
    if n == 0 || (deleted.is_empty() && !moves && !changed_own.iter().any(|c| *c)) {
        return Vec::new();
    }
    if !deleted.is_empty() {
    let mut inside = vec![Span::Empty; n];
    if moves {
        for new in changes.new {
                *slot = slot.join(super::groups::span_of(&new.shape, &mut work.group_boxes));
            }
            if let Some(slot) = below.get_mut(at) {
                *slot = true;
            }
        }
    }
            && super::groups::face_of(node.shape, figures.get(&(page_id, node.id)).map(|f| &**f)).is_none()
        {
            out.push(node.id);
        }
    }
    out
/// (`replaced_groups`) is in `new_ids` although the index holds it: its element goes and another is made in its place, so an end glued to it is glued anew, to the new one ( the file's connections are the model's even when only that changed).
    let starved = |held: usize| WriteError::Limit { what: "memory for the connections of a page", max: held as u64 };
    // The model's connections, with the `ID` of the shape each joins to.
    for c in &mine {
    // The file's: the connections whose two shapes the reader models (every one the reader made).
    // The ends a connection was lost from or gained on, by the connector's ordinal and the end (the begin first): a connector the model deleted has nothing to write.
    let mut touched: std::collections::BTreeSet<(u32, bool)> = std::collections::BTreeSet::new();
    // What each end is glued to, in the file and in the model, by the connector's ordinal and the end. An end the file glues to two places is the reader's to have read once.
    let mut glued_now: HashMap<(u32, bool), (Joined, u32, u32)> = HashMap::new();
    glued_now.try_reserve(touched.len()).map_err(|_| starved(touched.len()))?;
    for (join, id) in &now {
    let mut glued_before: HashMap<(u32, bool), (Joined, u32)> = HashMap::new();
    glued_before.try_reserve(touched.len()).map_err(|_| starved(touched.len()))?;
    for join in &before {
    for (ord, start) in touched {
    // A connector's begin before its end, as a new connector's ends are named.
    out.sort_unstable_by_key(|e| (e.ord, !e.start));
    Ok((out, new_connects))
}

#[cfg(test)]
mod tests {
    fn sheet(cells: &[(&str, Cell)]) -> Sheet {
    fn number(n: f64) -> Cell {
        // L10: a cell with a formula is the same whatever the calculation made of it (its cached value); one without is the same by value.
}
