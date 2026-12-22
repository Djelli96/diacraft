//! The shapes of a page.
//!
//! **Which elements are shapes, and which are modelled.** A page's drawing shapes are numbered in document order, pre-order (see
//! `index.rs`). This reader models the plain shapes (`draw:rect`, `draw:ellipse`, `draw:circle`, `draw:line`, `draw:polyline`,
//! `draw:polygon`, `draw:path`, `draw:regular-polygon`), frames holding a `draw:text-box` or a `draw:image`, custom shapes (`custom.rs`),
//! connectors (`connectors.rs`), groups with their members inside them, and the objects it cannot draw (frames holding an
//! object, `draw:measure`, `draw:caption`, `draw:control`, `dr3d:scene`, and custom shapes with fontwork), each a `Foreign` shape
//! on its frame, drawn from its replacement image when it has one and counted by kind. Only a hyperlink wrapper (`draw:a`) is still numbered
//! and kept whole in the page's passthrough as the file has it, and counted by kind; its child shape is numbered and kept with it.
//!
//! **A shape's cells**: its frame, its geometry (`geometry.rs`), the four standard connection
//! rows, its layer, its names, its style links and local cells (of
//! the defaults), and its text (`text.rs`). Every attribute the reader does not map is kept in the shape's `raw`, and every child it does
//! not read in its `passthrough`, as the file has them.
use diacraft_doc::{
    Cell, CellName, ForeignData, Kept, Links, Media, Passthrough, RawAttrs, RawElement, RawNode, Row, RowKey, Section, Shape, ShapeType, Sheet,
};

use super::Reader;
use super::alt;
use super::cells::{self, Forms};
use super::extrude;
use super::geometry::{self, ArcAxes, Budget};
use super::held;
use super::layers;
use super::names::{Attrs, Names, Ns};
use super::props::{self, Out, Serves, View};
use super::sheets::{self, Sheets};
use super::styles::{Family, File, Kind, P, Resolved, Resolver, StyleSet};
use super::text;
use super::texts::StyleTexts;
use super::units::{self, LenUnit, Length};
use crate::error::{LimitKind, OdgError};
use crate::package::{Package, percent_decode};
use crate::write::groups::FaceMark;

mod turned;
    /// and the connection rows of each size (at most [`MOST_SHARED`] sizes).
    rectangle: Option<Arc<Section>>,
    connections: HashMap<SizeKey, Arc<Section>>,
    pictures: HashMap<String, Option<Arc<Media>>>,
    /// The PNG that stands for each SVG or WebP picture a frame shows: the picture and its replacement.
    stand_ins: Vec<(Arc<Media>, Arc<Media>)>,
impl Shared {
    pub(super) fn attr_lists(&self) -> &HashMap<String, RawAttrs> {
    pub(super) fn keep_attr_list(&mut self, key: String, list: &RawAttrs) {
    pub(super) fn kept_list(&self, key: &str) -> Option<Passthrough> {
        self.kept_lists.get(key).cloned()
    }

    pub(super) fn keep_kept_list(&mut self, key: String, list: &Passthrough) {
    pub(super) fn style_name(&self, name: &str) -> Option<Arc<str>> {
        self.style_names.get(name).cloned()
    }

    pub(super) fn keep_style_name(&mut self, name: &Arc<str>) {
    pub(super) fn take_stand_ins(&mut self) -> Vec<(Arc<Media>, Arc<Media>)> {
    pub(super) fn picture_entries(&self) -> impl Iterator<Item = &str> {
pub(super) const MOST_SHARED: usize = 4096;
pub(super) const MOST_INTERNED_BYTES: usize = 256;

    pub annotations: super::comments::PageAnnotations,
    pub annotations: super::comments::PageAnnotations,
pub(super) fn frame_holds_object<'t>(names: &mut Names<'t>, el: &'t El) -> bool {
/// What an object with no picture is called on the box that stands for it (the words), by the word it is counted under.
/// `frame_object` is a frame's, which [`frame_object_label`] tells.
/// Counts an object DiaCraft does not draw (`object`, the word it is counted under) among what is kept unmodelled, and, for a form control (`kind`), among what the drawing does not hold
/// A copy written from the model writes it as a plain shape, so the open names it. **A callout, a dimension line and a 3-D scene are not counted** (the owner's
/// ruling Q-ODGCOPY (a), 2026-12-06): a copy writes each as its own element again, from the element the shape holds. A frame's object is a frame still, and comes
    r.take_items(super::cost::SECTION + super::cost::ROW)?;
/// (`write::scene_turn`), so its carried frame is not judged by the box ([`crate::ext::tier3::stale_pose`]).
        r.take_items(super::cost::SECTION + super::cost::ROW)?;
/// The `User` row `ODFObject` of an object with no picture: its `Value` holds the words that name it, which the renderer draws in the box that stands for it
enum FrameShows<'t> {
    Text(&'t El),
    Image(&'t El),
    Object,
}

fn frame_shows<'t>(names: &mut Names<'t>, package: Option<&Package>, el: &'t El) -> FrameShows<'t> {
                inline_bytes(r, &pieces).map(|bytes| (crate::picturetype::INLINE_PART.to_owned(), bytes))
fn style_group_frame(r: &mut Reader, cx: &Cx<'_>, graphic: Option<usize>) -> Option<crate::write::groups::KeptFrame> {
fn style_dia(r: &mut Reader, cx: &Cx<'_>, attrs: &super::names::Attrs<'_>) -> (Option<u32>, bool, Option<FaceMark>) {
/// `draw:mirror-vertical`, unless the geometry is an object the reader does not draw) are `FlipX` and one more `FlipY` ([`custom_geometry`]). The walk has entered `el`.
    attrs: &super::names::Attrs<'t>,
fn points_reversed<'t>(r: &mut Reader, cx: &Cx<'_>, kind: Kindof, attrs: &super::names::Attrs<'t>) -> Result<bool, OdgError> {
fn flips_said<'t>(r: &mut Reader, cx: &Cx<'_>, attrs: &super::names::Attrs<'t>) -> Result<Option<[Option<bool>; 2]>, OdgError> {
    attrs: &super::names::Attrs<'t>,
fn picture_mirrors<'t>(r: &mut Reader, cx: &Cx<'_>, names: &mut Names<'t>, el: &'t El, attrs: &super::names::Attrs<'t>) -> (bool, bool) {
    // The walk keeps its own stack of (element, declarations to undo): no input makes it recurse.
    let mut order: Vec<Met<'t>> = Vec::new();
    // The groups by `draw:name`, counted in the pre-order of the page (members of groups included): a group's number among those of its name, and in the end how many
    // groups the page has of each name.
    let mut group_names: HashMap<&'t str, u32> = HashMap::new();
    let mut by_name: HashMap<&'t str, usize> = HashMap::new();
    let mut flipped: HashSet<usize> = HashSet::new();
    let mut own: HashSet<usize> = HashSet::new();
    let mut seen: Vec<super::onto::Seen<'t>> = Vec::new();
    let mut placed: HashMap<usize, Placed> = HashMap::new();
    // The groups (by their place in `order`) whose own figure the walk has met: a group has one at most.
    let mut faced: HashSet<usize> = HashSet::new();
    let mut terms = 0usize;
    enum Step<'e> {
        /// An element, whether its parent is modelled, and the group it is a member of (its place in `order`).
        Enter(&'e El, bool, Option<usize>),
        Leave(usize),
    }
    let children = |el: &'t El, modelled: bool, parent: Option<usize>| -> Vec<Step<'t>> {
    };
    let mut stack: Vec<Step<'t>> = children(page, true, None);
    let most = r.limits.max_shapes_per_page.min(diacraft_doc::MAX_SHAPES_PER_PAGE);
                    continue;
                };
                if order.len() >= most {
                    seen.push(connector_seen(names, el, key, &attrs));
                    by_name.entry(id).or_insert(key);
                    // Only a shape a connector can name is asked how its glue points are numbered.
                    if modelled && glue_flipped(r, cx, names, el, kind, &attrs, &mut terms) {
                        flipped.insert(key);
                    }
                    if modelled && let Some(found) = placed_by_data(r, cx, names, el, kind, &attrs, &mut terms)? {
                        placed.insert(key, found);
                    let count = group_names.entry(name).or_insert(0);
                        own.insert(key);
                let face = face_of_element(r, marked, (kind, modelled, parent), &mut faced);
                let name = attrs.peek(Ns::Draw, "name");
                let at = order.len();
                order.push(Met {
            }
        }
    }
    // A group finds its entry now that every group is counted: by its number among those of its name, or by its name alone when no other group of the page has it (an
    // entry with no `nth`: the review's reader side, where an entry bound to the first group of a name that others had come to share).
    let mut sides: HashMap<usize, [u32; 4]> = HashMap::new();
    for met in &mut order {
    r.path_units(terms);
    Ok(Pass1 { numbers: out, names: by_name, flipped, own, sides, placed, ambiguous: ambiguous_stamps(r, &order)?, seen })
}
    fn of_frame(pin: (f64, f64), w: f64, h: f64, angle: f64) -> Bounds {
    fn of_ends(a: (f64, f64), b: (f64, f64)) -> Bounds {
    fn union(self, o: Bounds) -> Bounds {
    positions: Option<Box<MemberPositions>>,
    /// The points the shape takes up on the page where the box's corners are not them ([`turned::leaf_corners`], a turned group's place): what the box of a turned group round it is made of.
    corners: Option<Box<turned::Corners>>,
    /// What tier 2 carried over the markup's turn and route.
    carried: turned::Carried,
    /// The markup shears the shape's frame.
    sheared: bool,
    frame_formulas: Vec<(diacraft_doc::CellName, diacraft_doc::Cell)>,
    fn points(&self) -> turned::Corners {
    fn index_stale(&mut self, index: &mut PageShapes) {
    /// The values DiaCraft's data gives the places its formulas control, as the model had them in the group's frame: what a group on its face's frame is judged by ([`face_frame`]).
    carried: Positions,
    style_file: super::styles::File,
    pins: [Option<diacraft_doc::FormulaSlot>; 2],
    numbers: &'a HashMap<usize, Numbered>,
    ids: connectors::Ids<'t>,
    index: PageShapes,
    connects: Vec<diacraft_doc::Connect>,
    glued: Vec<diacraft_doc::Connect>,
    /// The `ID`s of the page's modelled shapes, made at the first carried glue ([`Scope::modelled_ids`]).
    modelled: Option<HashSet<u32>>,
    /// How deep in groups the shapes being read are.
    depth: usize,
    group_ordinal: Option<u32>,
    /// The ends of connectors that name another connector, glued to a row of it.
    onto: super::onto::Onto,
    fn modelled_ids(&mut self) -> &HashSet<u32> {
/// What a `Connect` row costs the item cap: its place in the page's list and its two small names, by the law of the memory tests ([`super::cost::CONNECT`]; it was four items, about 190 bytes).
const CONNECT_ITEMS: usize = super::cost::CONNECT;
    // The page's index holds the sides of **every** group whose entry says them, glued to or not (a save compares them with the ones it writes).
    let sides: HashMap<u32, [u32; 4]> =
        pass.sides.iter().filter_map(|(key, sides)| pass.numbers.get(key).filter(|n| n.modelled && !n.copy).map(|n| (n.id, *sides))).collect();
    // The ends that name another connector are glued to a row at the place the file draws them.
    let onto = super::onto::resolve(&pass.seen, &pass.names, |key| pass.numbers.get(&key).filter(|n| n.modelled).map(|n| n.id));
    r.ring_steps(onto.steps);
    let Level { mut shapes, passthrough, .. } = read_level(r, names, cx, page, pcx, &mut sc, true)?;
    // The glue DiaCraft's data carries is a `Connect` row of the page when the shape it names is on the page, and none when it is not (a shape of the file the data was made for is gone, or
    // the data was written by hand): one look in a set of the page's modelled `ID`s for the page, made when there is any glue.
    // By `draw:z-index` where present, a shape without one at its document position, document order breaking ties.
    let sorted: Vec<Arc<Shape>> = order.iter().filter_map(|(_, at)| taken.get_mut(*at).and_then(Option::take)).map(|b| Arc::new(b.shape)).collect();
    let mut shapes: Vec<Built> = Vec::new();
    let mut passthrough = Passthrough::new();
    let mut face: Option<(Built, FaceMark)> = None;
    let mut layer_sets = 0usize;
    // The places of the shape elements kept unmodelled (a hyperlink wrapper), each as the number of modelled shapes before it: one with a modelled shape after it changes its place in a copy.
    let mut kept_shapes: Vec<usize> = Vec::new();
        let mark = names.enter(child);
        let modelled_before = shapes.len();
        match shape_kind(names, child) {
            Some(kind) => {
                let Numbered { ordinal, id, copy, bound, face: figure, .. } = sc
                    .numbers
                    .get(&(child as *const El as usize))
                    .copied()
                    .unwrap_or(Numbered { ordinal: 0, id: 0, copy: false, kind, modelled: false, bound: Binding::No, face: None });
                match read_shape(r, names, cx, child, kind, pcx, sc, (ordinal, id, copy, bound))? {
                        let group = sc.numbers.get(&(parent as *const El as usize)).map_or(0, |g| g.ordinal);
                        sc.index.note_face(ordinal, group);
                        face = figure.map(|mark| (built, mark));
                    }
                    // A deleted-member marker an earlier build gave an element (item 7): no shape of the index, of the high-water mark or of any count.
                    Some(built) if built.shape.del => {
                        sc.index.note_marker(ordinal);
                        shapes.push(built);
                    }
                    Some(mut built) => {
                        sc.index.note(ordinal, id, true);
                        if copy {
                            sc.index.note_copy(id);
                        }
                        if built.tier2 {
                            sc.index.note_tier2(id);
                            sc.index.note_shape_colour_formulas(id, &built.shape.sheet, |n| r.take_items(n))?;
                            sc.index.note_run_colour_rows(id, &built.shape.sheet, |n| r.take_items(n))?;
                        }
                        if is_page {
                            built.index_stale(&mut sc.index);
                        }
                        if let Some(natives) = built.natives.take() {
                            sc.index.note_natives(id, natives);
                        shapes.push(built);
                    }
                    None => {
                        note_kept(r, child, sc.numbers, &mut sc.index);
                        keep_element(r, names, &mut passthrough, modelled_before, child)?;
                        kept_shapes.push(modelled_before);
                    }
                }
            }
            None if is_page => match names.element(child) {
                    layer_sets += 1;
                    if layer_sets > 1 || !layers::rows_say_all(names, child) {
                        keep_element(r, names, &mut passthrough, modelled_before, child)?;
                (ns, "annotation") if super::comments::is_annotation(ns, "annotation") && matches!(sc.index.source, PageSource::Page(_)) => {
                    if !super::comments::take(r, names, child, &mut pcx.annotations)? {
                        r.keep("annotation");
                        keep_element(r, names, &mut passthrough, modelled_before, child)?;
                    }
                }
                _ => {
                    r.keep("page_child");
                    keep_element(r, names, &mut passthrough, modelled_before, child)?;
                }
            },
            None => {
                r.keep(kept_word(names, child, false));
                keep_element(r, names, &mut passthrough, modelled_before, child)?;
            }
        }
        names.leave(mark);
    }
    // A copy written from the model puts the shapes it keeps unmodelled after the ones it models: one that had a modelled shape over it is then drawn over that shape, and
    // the open names it.
    let moved = kept_shapes.iter().filter(|before| **before < shapes.len()).count();
    if moved > 0 {
        r.not_kept("shape_order", moved as u64);
    }
    Ok(Level { shapes, passthrough, face })
/// ([`super::cost::KEPT_SLOT`]).
fn keep_element(r: &mut Reader, names: &Names<'_>, passthrough: &mut Passthrough, after: usize, el: &El) -> Result<(), OdgError> {
    r.take_items(element_cost(el).saturating_add(super::cost::KEPT_SLOT))?;
pub(super) fn element_cost(el: &El) -> usize {
    items.saturating_add(super::cost::text(bytes).div_ceil(super::ITEM_BYTES))
}

/// An element and everything in it, as the model keeps an unknown element. The tree is at most the container's depth cap deep, so the
/// recursion is bounded by it.
pub(super) fn raw_element(el: &El) -> RawElement {
    RawElement {
        name: Arc::from(el.name.as_str()),
        attrs: RawAttrs::from_pairs(el.attrs.iter().map(|(k, v)| (k.as_str(), v.as_str()))),
        children: el.children.iter().map(raw_node).collect(),
    }
pub(super) fn raw_element_in(r: &mut Reader, names: &Names<'_>, el: &El) -> Result<RawElement, OdgError> {
    let Some(free) = crate::write::kept::free_prefixes(made) else { return Vec::new() };
            crate::write::kept::declaration_ok(prefix, uri)
pub(super) fn bind_locals(r: &mut Reader, names: &Names<'_>, made: &mut RawElement) -> Result<(), OdgError> {
            && crate::write::kept::declaration_ok(prefix, uri)
fn raw_node(node: &Node) -> RawNode {
    match node {
        Node::El(el) => RawNode::Element(raw_element(el)),
        Node::Text(t) | Node::CData(t) => RawNode::Text(Arc::from(t.as_str())),
        Node::Comment(c) => RawNode::Comment(Arc::from(c.as_str())),
        Node::Pi { target, data } => RawNode::Pi { target: Arc::from(target.as_str()), data: Arc::from(data.as_str()) },
    }
}

/// a frame's (a text box, a picture: measured LibreOffice 26.8.2.2 placing a frame's `draw:glue-point` as a custom shape's) frame's; a polygon's, a
/// polyline's or a path's is the box of its outline, which its geometry gives (`connectors::outline_extent`, in [`read_shape`]); a line's is the box of its two ends
/// (measured LibreOffice 26.8.3.1); any other shape's points are read in its own frame, as before (an arc's are on the box of the arc it draws, measured by
/// and not built).
#[cfg(kani)]
mod connector_label_proofs {
    use super::*;
}

fn number_of(sheet: &Sheet, name: &str) -> Option<f64> {
/// [`parse_transform`] without the reader's counts: it adds the terms it looked at, the one past the most included, to `terms`.
/// Puts a cell directly under the sheet, taken from the document's total first.
pub(super) fn put(r: &mut Reader, sheet: &mut Sheet, name: &'static str, cell: Cell) -> Result<(), OdgError> {
/// A row of a section keyed by `IX`.
pub(super) fn row(ix: u32, row_type: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
pub(super) struct Units {

/// Keeps in `glue` the ends glued to a connector whose carried place the markup still has: an end glued to a connector is written free (Q-CG1) and its glue is carried, and it holds
fn onto_rows(r: &mut Reader, places: &[super::onto::At], line: &connectors::Line, page_height: f64) -> Result<Vec<Arc<Row>>, OdgError> {
        r.take_items(super::cost::ROW)?;
        let rows = spec.rows.len().saturating_mul(super::cost::ROW);
        r.take_items(super::cost::SECTION + if spec.no_fill { super::cost::SECTION_CELLS } else { 0 } + rows)?;
fn take_len(r: &mut Reader, attrs: &mut super::names::Attrs<'_>, ns: Ns, local: &str) -> Option<Length> {
#[allow(clippy::too_many_arguments)]
fn read_shape<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    el: &'t El,
    kind: Kindof,
    pcx: &mut PageCx,
    sc: &mut Scope<'_, 't>,
    numbered: (u32, u32, bool, Binding),
) -> Result<Option<Built>, OdgError> {
    let (ordinal, id, copy, bound) = numbered;
        Kindof::Frame => Some(frame_shows(names, cx.package, el)),
    let mut object: Option<&'static str> = match (kind, shows) {
    let frame_label = (object == Some("frame_object")).then(|| frame_object_label(names, el));
    let mut odf_kept = Kept::default();
    let style = shape_style(r, cx, graphic, paragraph, !copy)?;
    let transform = match attrs.peek(Ns::Draw, "transform") {
        None => None,
        Some(_) if kind == Kindof::Group => None,
        Some(text) => match parse_transform(r, text) {
            Some(t) => {
                attrs.take(Ns::Draw, "transform");
    // The frame, and what is glued at each end of a connector.
    let ends = glued_ends(r, &mut attrs, (kind, el), sc);
    let one_d = matches!(kind, Kindof::Line | Kindof::Connector | Kindof::Object("measure"));
    let reversed = !copy && points_reversed(r, cx, kind, &attrs)?;
    let mut line = None;
    let mut sheared = false;
    let mut corners = None;
    let (mut w, mut h, mut bounds) = if kind == Kindof::Group {
        (0.0, 0.0, Bounds { x0: 0.0, x1: 0.0, y0: 0.0, y1: 0.0 })
    } else if one_d {
        let (w, h, bounds, l) = read_line(r, &mut attrs, &mut sheet, transform.as_ref(), pcx.height, ends, reversed)?;
        line = Some(l);
        (w, h, bounds)
    } else {
        let (w, h, bounds, shear) = read_2d(r, &mut attrs, &mut sheet, kind, transform.as_ref(), pcx)?;
        sheared = shear;
        (w, h, bounds)
    };
    // A group's frame is the box of its members: they are read first, and then measured in it.
    let mut members: Vec<Built> = Vec::new();
    // The words a group's face holds, put on the group once its entry is.
    let mut group_words: Option<FaceWords> = None;
    if kind == Kindof::Group {
        if sc.depth >= MOST_GROUP_DEPTH {
        sc.depth += 1;
        let parent = sc.group_ordinal.replace(ordinal);
        let level = read_level(r, names, cx, el, pcx, sc, false);
        sc.group_ordinal = parent;
        sc.depth -= 1;
        let Level { shapes, passthrough, face } = level?;
        odf_kept.kept = passthrough;
        members = shapes;
        let styled = style_group_frame(r, cx, graphic);
        (w, h, bounds, group_words, corners) =
            group_place(r, (&pcx.groups, bound, &shape, styled), (&mut sheet, &mut members, &mut sc.index, ordinal), face)?;
        put_member_formulas(r, &mut members)?;
        shape.kind = ShapeType::Group;
    }
    style_mirrors_of_picture(r, cx, &mut sheet, (shows.as_ref(), graphic))?;
    // Geometry by kind.
    let u = units_of(&sheet);
    let mut boxed = glue_box(kind, attrs.peek(Ns::Draw, "kind"));
    let mut text_turn = None;
    match kind {
        Kindof::Rect => {
            rectangle(r, cx, &mut sheet)?;
            rounding(r, &mut attrs, &mut sheet)?;
        }
        Kindof::Ellipse | Kindof::Circle => ellipse_geometry(r, &mut attrs, &mut sheet, kind, (w, h), u)?,
        Kindof::Line => line_geometry(r, &mut sheet, w, u)?,
        Kindof::Polyline | Kindof::Polygon | Kindof::Path => {
            let sections = poly_geometry(r, &mut attrs, kind, pcx, (w, h))?;
            boxed = outline_boxed(&sheet, &sections, (w, h)).unwrap_or(boxed);
            geometry_sections(r, sections, w, h, &mut sheet)?;
        }
        Kindof::RegularPolygon => regular_polygon_geometry(r, &mut attrs, &mut sheet, pcx, (w, h))?,
        // A text frame has the rectangle, so that its style's fill and line draw.
        Kindof::Frame if matches!(shows, Some(FrameShows::Text(_))) => rectangle(r, cx, &mut sheet)?,
        Kindof::Custom => {
            let made = custom_geometry(r, names, cx, el, &mut sheet, (w, h, u), pcx, &style)?;
            object = object.or(made.object);
            if let Some(line) = line {
                has_connector_path = connector_geometry(r, &mut attrs, &mut sheet, &line, pcx, w, u)?;
            }
            for (which, glue) in [(connectors::Which::Begin, ends[0]), (connectors::Which::End, ends[1])] {
                    sc.connects.push(connectors::connect(id, which, glue));
    let place = turn_text(r, &mut sheet, kind, text_turn, boxed)?;
    // The points the shape takes up, from what the markup gives (a group's are what [`group_place`] found).
    corners = turned::corners_of(kind, corners, &sheet, line);
    // The four standard connection rows, shared by shapes of one size, and the glue points a shape lists.
    let element_glue = connectors::glue_points(r, names, el, (w, h), u, extra_glue.len(), place)?;
    extra_glue.extend(element_glue);
    let (standard_glue, mut extra_glue) = own_glue(cx, (kind, copy, graphic), standard_glue, extra_glue);
    extra_glue.extend(rows_for_ends(r, sc, el, line.as_ref(), pcx.height)?);
    connection_rows(r, cx, &mut sheet, (w, h, u), (standard_glue, place), extra_glue)?;
    // The style's local cells.
    sheets::apply(r, &mut sheet, clone_out(&style.local))?;
    let (container, inner) = match shows {
        Some(FrameShows::Text(text_box)) => {
            let mark = names.enter(text_box);
            keep_untaken(r, names, text_box, &mut odf_kept.kept)?;
            (Some(text_box), mark)
        }
        Some(FrameShows::Image(image)) => {
            let mark = names.enter(image);
            shape.kind = ShapeType::Foreign;
            let mut foreign = picture(r, names, cx, image)?;
            keep_image_text(r, names, image, &mut foreign)?;
            replacement(r, names, cx, el, image, &foreign)?;
            shape.foreign = Some(Arc::new(foreign));
            shape.kind = ShapeType::Foreign;
            let mut mark = 0;
            if let Some(image) = replacement_image(names, el) {
                mark = names.enter(image);
                shape.foreign = Some(Arc::new(picture(r, names, cx, image)?));
                shown_image = Some(image);
            }
            (None, mark)
        }
        None => (if kind == Kindof::Group || object.is_some() { None } else { Some(el) }, 0),
    };
    if object.is_some() && shape.kind != ShapeType::Foreign {
        shape.kind = ShapeType::Foreign;
    }
    mark_object(r, &mut sheet, &shape, object, frame_label)?;
    if let Some(container) = container {
        let t = text::read(r, names, cx, container, &style.text_layers, style.text_size)?;
        bare_text = keep_empty_text(r, names, container, t.text.is_none(), &mut odf_kept.kept)?;
        rows_of_text(r, &mut sheet, &t)?;
        shape.text = t.text.map(Arc::new);
        text_paragraphs = t.odf;
        mark_text_object(r, &mut sheet, t.holds_object)?;
    }
    names.leave(inner);
    let carries_data = !copy && graphic.and_then(|g| cx.set.get(g)).is_some_and(|s| !s.common && !s.dia.tier2.is_empty());
    put_default_label_angle(r, &mut sheet, carries_data, (kind, sc.depth, transform.is_some(), shape.text.is_some()), place.angle)?;
    // Children of the element that are not text: kept, in place.
    let keep = match (kind, shows) {
        (Kindof::Frame, Some(FrameShows::Object)) => Keep::AllBut(shown_image),
        (Kindof::Frame, _) => Keep::AllBut(shows.and_then(FrameShows::child)),
        _ if object.is_some() => Keep::AllBut(None),
    let alt = alt::find(names, el);
    alt.put(r, &mut sheet)?;
    keep_children(r, names, el, &mut odf_kept.kept, keep, &alt)?;
    // Attributes not mapped: kept as the file has them (`keep_attributes`).
    odf_kept.raw = keep_attributes(r, names, &attrs, cx.legacy)?;
    let mut carries_tier2 = false;
    let mut positions = None;
    let (frame_formulas, entry_markers) = put_group_entry(r, pcx, (kind, bound), &mut shape, &mut sheet, (&members, sc.depth == 0))?;
    put_face_words(r, &mut shape, &mut sheet, group_words)?;
    if !copy && kind != Kindof::Group {
        let set = cx.set;
        if let Some(dia) = graphic.and_then(|g| set.get(g)).filter(|s| !s.common && !s.dia.tier2.is_empty()) {
            let mut tier2 = crate::ext::payload::decode(r, &dia.dia.tier2)?;
            put_back_markup(&mut tier2, &mut odf_kept);
            positions = member_positions(r, sc, dia, &tier2, (id, ordinal), bounds, line)?;
            // A member's carried place and size are measured as the markup's are, before what tier 3 judges of them.
            let resized = keep_markup_places((sc.depth > 0, flips_ride_in_data(kind, shows)), &sheet, &mut tier2);
            (stale, stale_link, natives) = judge_tier2(r, names, el, kind, (&shape, &sheet, &style.local.other_ends), &mut tier2)?;
            extruded = extrudes(kind, object)
                .then(|| extrude::judge_data(r, names, (set, el, graphic), &mut tier2, (&mut stale, &mut natives)))
                .transpose()?;
            reconcile_bend(r, has_connector_path, &mut sheet, &mut tier2)?;
            keep_field_markup(r, set, &sheet, shape.text.as_deref(), tier2.text.as_mut(), &mut text_paragraphs)?;
            // The glue points the markup gave, whose rows a carried `Connection` section replaces: a row of it that is still what its element gives has the element held again.
            let glue = if tier2.sections.iter().any(|s| s.name.as_str() == "Connection") { connectors::markup_glue_rows(&sheet) } else { Vec::new() };
            // An end glued to a connector is written free (Q-CG1) and its glue is carried: it holds only while the markup puts the end where the carried cells do. An end another program
            // moved is free at the markup's place, and the carried formula is not taken (the cells win over carried data).
            keep_glue_held(&mut tier2, &sheet, &mut carried_glue);
            own_markers = shell_markers(r, tier2.vsdx.as_deref(), sc.depth)?;
            crate::ext::payload::apply(tier2, &mut shape, &mut sheet)?;
            if !carried_glue.is_empty() {
                glue_carried_ends(r, &mut sheet, &carried_glue, sc.modelled_ids());
                sc.glued.push(end.connect(shape.id));
            }
            connectors::restore_held_glue(r, &mut sheet, &glue)?;
            carries_tier2 = true;
        }
    }
    // The effect cells of an extrusion the markup says: of a shape with no data of DiaCraft's all of them, of one with some what another program changed.
    let record = extrudes(kind, object).then(|| extrude::read_into(r, names, (cx.set, el, graphic), extruded, &mut sheet)).transpose()?.flatten();
    if carries_tier2 {
        // The elements are what another program edits, and DiaCraft's data may have been kept through an edit: where a carried row says another text, the element's stands.
        alt.reconcile(r, &mut sheet)?;
    }
    let natives = with_name(kind, &shape, natives);
        kind,
        el,
        attrs: &attrs,
        graphic,
        transform: transform.is_some(),
        one_d,
        style_name,
        kept: odf_kept,
        paragraphs: text_paragraphs,
        frame_text: shows_text(shows.as_ref()),
        bare_text,
        geometry_carried,
        gradient_carried,
        record,
    };
    held::shape_data(r, names, cx.set, cx.shared, &mut shape, &sheet, facts)?;
    shape.sheet = Arc::new(sheet);
    // The members, with the markers of the group's entry put back at their places (R28 item 4), or the markers of a shape written as one element.
    let mut children: Vec<Arc<Shape>> = members.into_iter().map(|b| Arc::new(b.shape)).collect();
    crate::delmarkers::put_back(
        &mut children,
        entry_markers.into_iter().filter(|(_, m)| crate::delmarkers::fits(m, sc.depth.saturating_add(1))).collect(),
    );
    children.extend(own_markers);
    shape.children = diacraft_doc::SharedVec::from_vec(children);
    Ok(Some(Built { shape, z, bounds, tier2: carries_tier2, positions, corners, carried, sheared, stale, stale_link, natives, frame_formulas }))
/// placeholder outline of its element makes (the element was held as the guide's own, a VSDX file carried it, and the next `.odg` wrote it for the outline
/// and gave the guide a rectangle, with DiaCraft's data of the shape judged stale against it).
/// carry) stamps the fingerprint of the output it leaves as it is from this, so that a rename in another program is told (the review's probe E). A group's names are in
    let natives = super::outputs::natives(r, names, el, outline_kind(kind), (shape, sheet, other_ends), &needs)?;
            if entry.cells.get(name).is_some_and(|cell| crate::write::groups::rides_as_frame_formula(name, cell))
/// **A group's own frame formulas put over the cells the reader rebuilt** (the owner's Q35 (a)): each takes its place while the value the entry holds for it is the rebuilt one at the precision
            _ => crate::write::groups::tolerance(largest),
    kept: crate::write::groups::KeptFrame,
    let tolerance = crate::write::groups::tolerance(w.abs().max(h.abs()));
    sections: Vec<Arc<diacraft_doc::Section>>,
}

    let text = face.shape.text.as_ref().filter(|_| crate::write::groups::holds_text(&face.shape))?;
    let sections = face.shape.sheet.sections.iter().filter(|s| crate::write::groups::TEXT_SECTIONS.contains(&s.name.as_str())).cloned().collect();
    sheet.sections.retain(|s| !crate::write::groups::TEXT_SECTIONS.contains(&s.name.as_str()));
/// frame and its figure only to a group that has no entry** ([`fold_face`]): DiaCraft's entry carries the group's `Geometry` and frame, and wins, as it did before the figure was written; the figure
    if face.sheared || crate::write::groups::turn_of_sheet(figure) != [0.0; 3] {
/// origin (CodeRabbit s3-05 #1).
    if crate::write::groups::holds_text(&face.shape) {
/// The entries of a page's groups, how one group finds its own in them, the group, and the frame its own style keeps (a flat drawing's).
type GroupKey<'a> = (&'a crate::ext::docfile::PageGroups, Binding, &'a Shape, Option<crate::write::groups::KeptFrame>);

#[allow(clippy::type_complexity)]
) -> Result<(f64, f64, Bounds, Option<FaceWords>, Option<Box<turned::Corners>>), OdgError> {
    style: &super::styles::OdfStyle,
    r.take_model_bytes(super::cost::held(size_of::<MemberPositions>()))?;
    r.take_model_bytes(super::cost::slot(size_of::<crate::ext::fingerprint::Key>()) + super::cost::held(axis.len()))?;
/// **A member's place is judged in the frame it is measured in** (CodeRabbit s3-05 #4): a group on its face's frame measures its members from the face's corner, while [`finish_member`] judged them
fn finish_member(r: &mut Reader, m: &mut Built, positions: &MemberPositions, actual: Positions, index: &PageShapes) -> Result<(), OdgError> {
        r.take_model_bytes(super::cost::slot(size_of::<MemberOutput>()))?;
                styles_part: positions.style_file == super::styles::File::Styles,
                style,
                actual,
                written: positions.written,
            });
        }
    }
    Ok(())
}

        if (was - is).abs() <= crate::write::groups::tolerance(largest) {
        r.take_model_bytes(super::cost::slot(size_of::<crate::ext::fingerprint::Key>()) + super::cost::held(name.len()))?;
            crate::write::own::wrap_turn(held - now).abs() <= crate::ext::tier3::TURN_TOLERANCE
    x == y && crate::write::own::wrap_turn(said("Angle") - marked("Angle") - half).abs() <= crate::ext::tier3::TURN_TOLERANCE
/// Whether a style's `diacraft:glue="own"` says anything of a shape of this kind: a custom shape, whose geometry lists its points, and a line, whose `draw:glue-point` elements are
/// its points (the owner's ruling (b1)).
        r.take_items(super::cost::SECTION + 4 * super::cost::ROW)?;
                r.take_items(super::cost::SECTION + 4 * super::cost::ROW)?;
        r.take_items(super::cost::SECTION + 4 * super::cost::ROW)?;
        connection(&mut r.forms, w, h, u)
    } else {
        r.take_items(super::cost::SECTION)?;
    attrs: &mut super::names::Attrs<'_>,
    r.take_items(super::cost::SECTION + 2 * super::cost::ROW)?;
    attrs: &mut super::names::Attrs<'_>,
    attrs: &mut super::names::Attrs<'_>,
    r.take_items(super::cost::ROUTE_MARKER)?;
fn reconcile_bend(r: &mut Reader, has_path: bool, native: &mut Sheet, tier2: &mut crate::ext::payload::Tier2) -> Result<(), OdgError> {
fn replace_stale_bend<'a, R: 'a>(
#[cfg(any(test, kani))]
mod bend_proof {
    use super::*;
    #[cfg(kani)]
        let replaced = replace_stale_bend(4.0, saved_valid.then_some(old_end), public_valid.then_some(new_end), || {
    // Exercise the real cell decoder and Arc copy-on-write boundary that the array proof starts after.
    #[cfg(test)]
/// The geometry of a custom shape: its `draw:enhanced-geometry`, read into the sheet's sections and cells.
#[allow(clippy::too_many_arguments)]
fn custom_geometry<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    el: &'t El,
    sheet: &mut Sheet,
    size: (f64, f64, Units),
    pcx: &mut PageCx,
    style: &ShapeStyle,
) -> Result<CustomMade, OdgError> {
    let result = custom::read(r, names, eg, (w, h, u), &mut pcx.budget, has, true);
        r.take_items(super::cost::SECTION)?;
fn units_of(sheet: &Sheet) -> Units {
    attrs: &mut super::names::Attrs<'_>,
    attrs: &mut super::names::Attrs<'_>,
fn rounding(r: &mut Reader, attrs: &mut super::names::Attrs<'_>, sheet: &mut Sheet) -> Result<(), OdgError> {
    attrs: &mut super::names::Attrs<'_>,
/// Keeps the text children of `container` whole when its text is **empty** (no characters: R27, no `Text`), unless each is a `text:p` with no attribute and nothing in it
/// A heading, a list, a paragraph with a style or an attribute, a mark (a bookmark) are what an empty text still says, and the model holds a text only when it
/// they were in, **when one of them holds anything**: LibreOffice writes an empty `text:p` in every image, and an image of empty paragraphs keeps nothing, as before. Each is charged by its
fn rows_of_text(r: &mut Reader, sheet: &mut Sheet, t: &text::TextOut) -> Result<(), OdgError> {
    let _ = r;
    let (mut line, mut fill) = (link_g, link_g);
    let mut text_link = link_p.or(link_g);
                (line, fill, text_link) = (Some(l), Some(f), Some(t));
    let links = Links { line: Some(sheet_of(line)), fill: Some(sheet_of(fill)), text: Some(sheet_of(text_link)) };
        let resolved = cx.res.resolved(r, set, g)?;
        let full_view = view_from(r, cx, &[Some(g)])?;
        let mut full = Out::default();
        props::line_fill(r, &full_view, &own, &base, &mut full);
        let line_view = view_from(r, cx, &[line])?;
        let mut against_line = Out::default();
        props::line_fill(r, &line_view, &own, &base, &mut against_line);
        let against_fill = if fill == line {
            None
        } else {
            let fill_view = view_from(r, cx, &[fill])?;
            let mut out = Out::default();
            props::line_fill(r, &fill_view, &own, &base, &mut out);
    let mut full_text = sheets::convert(r, &mut cx.texts, &text_view, &own, full_size, &base, true)?;
    full_text.tabs = text_view.tabs().cloned();
    let mut against = sheets::convert(r, &mut cx.texts, &link_view, &own, link_size, &base, true)?;
    against.tabs = link_view.tabs().cloned();
    // Tab stops equal to those the text link gives are not local, as any other cell.
    let text_out = sheets::differing(r, full_text, &against);
    let made = Rc::new(ShapeStyle { links, local, text_layers: text_view.layers, text_size, patterns });
    let wanted = |a: &&super::names::Attr<'_>| no_picture || !(a.ns == Ns::Xlink && a.local == "href");
    if attrs.iter().any(|a| wanted(&a)) {
        r.take_items(super::cost::EXT_FOREIGN)?;
/// The table is the writer's too (`crate::picturetype`): a picture the writer writes under a type reads back as it.
fn signature(bytes: &[u8]) -> (&'static str, Option<&'static str>) {
    match crate::picturetype::held_kind(bytes) {
    Ok(Picture::Shown(Arc::new(Media { part: Arc::from(crate::picturetype::INLINE_PART), content_type: Arc::from(content_type), bytes })))
pub(super) fn inline_bytes(r: &mut Reader, pieces: &[&str]) -> Option<Arc<[u8]>> {
pub(super) fn resolve_href(package: &Package, href: &str) -> Option<String> {
    let value = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => u32::from(c - b'A'),
            b'a'..=b'z' => u32::from(c - b'a') + 26,
            b'0'..=b'9' => u32::from(c - b'0') + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        })
    };
        acc = (acc << 6) | value(c)?;
mod tests {
    use super::*;
        assert_eq!(
            with_object - with_picture,
            (super::super::cost::SECTION + super::super::cost::ROW + super::super::ITEMS_PER_CELL) as u64,
            "{with_object} against {with_picture}"
        );
    }

    /// The reader's judgement of a picture is the table the writer types a new picture by (`crate::picturetype`): each of the five kinds, and a format that is none.
            let kind = crate::picturetype::picture_kind(head).expect("a kind");
    #[test]
}
