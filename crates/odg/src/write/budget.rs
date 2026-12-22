//! **Which real outlines of polylines a save writes**. A read keeps at most [`Limits::max_items`] items of a drawing, and each point of a path is a row and two cells of the model
//! it makes. A drawing with outlines of hundreds of thousands of points written as paths is a file the writer cannot read back, so the save would be refused, where the shapes written as
//! rectangles (as they were before `PolylineTo` rows were written) save. So the shapes get their real outlines in the order of the pages until the room for points is used, and the ones after it
//! are written as rectangles with their own outlines carried in DiaCraft's data. A drawing with no `PolylineTo` row is written as it was.
//! that is measured: written once with every polyline outline a rectangle, that file read, and written again with the outlines that fit beside what the read took ([`room`]). A read that refuses
use std::collections::HashSet;

use diacraft_doc::{Document, Shape, Sheet};

/// What a read charges for one point of a path: the row it makes and its two cells (`read::cost::ROW` and twice `read::ITEMS_PER_CELL`: 21 and 8, the 29 the reader's refusal words give). The
/// figure is the reader's own, so that the two cannot drift apart.
/// The rows a path of one `PolylineTo` row adds beside its points: the move before it and its end.
const ROWS_BESIDE_POINTS: usize = 2;
/// **How many times the model's own figures ([`model_items`]) the cheap count takes a read of the drawing for.** Measured on 2026-12-03: a read of the file of rectangles of drawings of the
/// stencils' crops took 2.32 to 2.44 times the figures (100 of Bibb Lettuce, 100 to 300 of Curly Endive, the densest crop, and 100 of Granny Smith Apple), their formulas charged by their parse and
/// their data read back beside their paths. Three leaves room over that.
const SURELY_TIMES: usize = 3;

/// A shape with a polyline outline: its page's place in the document, its `ID`, and the points of its paths.
pub(crate) type Polyline = (usize, u32, usize);

/// The shapes with `PolylineTo` rows, pages in order, each page's shapes in order and a group before its members: the order a save writes them in.
            let points = points_of(&shape.sheet);
            if points > 0 {
                shapes.push((page_at, shape.id, points));
    let points = shapes.iter().map(|s| s.2).fold(0, usize::saturating_add);
    let need = points.saturating_mul(ITEMS_PER_POINT).saturating_add(model_items(doc).saturating_mul(SURELY_TIMES));
/// The room for path points in a read of the file, from the items `rectangles` a read of the same drawing with every polyline outline a rectangle took.
pub(crate) fn room(limits: &Limits, rectangles: u64) -> usize {
    let used = usize::try_from(rectangles).unwrap_or(usize::MAX).saturating_add(limits.max_items / MARGIN_PART);
    limits.max_items.saturating_sub(used)
    for &(page_at, id, points) in shapes {
        let need = points.saturating_mul(ITEMS_PER_POINT);
/// kept within what the write left of that memory beside the file ([`read_limits`]). `None` when it is not made or refuses the file: the file of rectangles is then the save.
    let held = read_limits(bytes, work.memory_room.checked_sub(len)?, limits, work)?;
/// What a read of `bytes` is held to with `room` bytes of memory for all it holds at once. The parts it inflates and the other files are taken from the room first, at the sizes the package states
/// for them: **each of them whole**, whatever the media budget, since a read inflates every picture the drawing names before it looks at that budget (`package::Inflate`; CodeRabbit s3-05 #3). A flat
/// drawing is one part, with its pictures in it, and its pictures are decoded within the budget. The parsed tree has what it may take at the reader's own cap, and at most half of the rest; the model
/// has what is left. Equal thirds would leave a model of the largest drawings no room, with a third held for pictures they do not have. `None` when the parts and pictures are past the room, or the
/// package does not open.
fn read_limits(bytes: &[u8], room: u64, limits: &Limits, work: &mut WriteWork) -> Option<Limits> {
    let rest = room.checked_sub(parts)?.checked_sub(pictures)?;
        max_media_bytes: pictures.min(limits.max_media_bytes),
/// The points of the paths of the `PolylineTo` rows of a shape's `Geometry`: for each row, the vertices its constructor's commas give (two types and then a pair for each) and the move and end
/// beside them.
fn points_of(sheet: &Sheet) -> usize {
    sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .flat_map(|s| s.rows.iter())
        .filter(|r| r.row_type.as_deref() == Some("PolylineTo"))
        .map(|r| {
            let text = r.cells.get("A").and_then(|c| c.value.as_ref()).map_or("", |v| v.text());
            let vertices = text.bytes().filter(|b| *b == b',').count().saturating_add(1).saturating_sub(2) / 2;
            vertices.saturating_add(ROWS_BESIDE_POINTS)
        })
        .fold(0, usize::saturating_add)
mod tests {
        // 100 points and the move and end are 102 points a shape, 2,958 items.
        assert!(shapes.iter().all(|s| s.2 == 102), "{shapes:?}");
        let order: Vec<(usize, u32)> = shapes.iter().map(|s| (s.0, s.1)).collect();
        assert_eq!(past(&shapes, 10 * 2_958), order[10..].iter().copied().collect(), "the ten after the room");
        assert!(past(&shapes, 20 * 2_958).is_empty(), "exactly enough");
        assert_eq!(past(&shapes, 20 * 2_958 - 1).len(), 1);
        assert_eq!(polylines(&drawing(&[shapes])), [(0, 2, 102), (0, 3, 102)]);
    /// A drawing surely fits while its points and three times its figures are within the read's items, less a sixteenth; the room is what a read of the rectangles left, less a sixty-fourth.
        assert!(!surely_fits(&doc, &shapes, &limits(3_000)), "2,958 items of points alone are past it");
        assert_eq!(room(&limits(64_000), 10_000), 64_000 - 10_000 - 1_000);
        assert_eq!(room(&limits(64_000), u64::MAX), 0);
        // 3,600 points are 104,400 items, and a read of 60,000 items takes some 1,900.
    /// saved with the outlines that fit.
        let doc = drawing(&[(1..=12).map(|id| long(framed(id, f64::from(id) * 0.5, 300), id)).collect()]);
        let options = WriteOptions { limits: limits(260_000), ..WriteOptions::default() };
        assert!(surely_fits(&doc, &polylines(&doc), &options.limits), "the cheap count passes it");
        let mut work = WriteWork::default();
        let written = write_counted(&doc, None, &options, &mut work).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((work.outline_trials, work.outline_reads), (1, 1), "the file of real outlines did not read, so the drawing was measured");
        let (_, report) = read(&written.bytes, &options.limits).unwrap_or_else(|e| panic!("{e}"));
        eprintln!("items {} notes {:?}", report.work.items, written.notes.len());
    /// A drawing the cheap count passes, whose real outlines take more memory than a save may hold where the rectangles do not (the read of the group members' positions is held to the memory),
    /// gives the rectangles, as the writer that wrote no polyline did, and is not refused.
    #[test]
    fn a_save_past_its_memory_with_real_outlines_gives_the_rectangles() {
        let doc = drawing(&[vec![grouped(12, 300)]]);
        let all = Arc::new(past(&polylines(&doc), 0));
        assert_eq!(all.len(), 12);
        let save = |memory: u64, outline_known: Option<Arc<HashSet<(usize, u32)>>>| {
            let options = WriteOptions { limits: Limits { max_write_memory: memory, ..Limits::default() }, ..WriteOptions::default() };
            let mut work = WriteWork { outline_known, ..WriteWork::default() };
            write_counted(&doc, None, &options, &mut work)
        let noted = |w: &crate::Written| w.notes.contains(&SaveNote::OutlinesOverBudget { shapes: 12 });
        let rectangles = least(&|m| save(m, Some(Arc::clone(&all))).is_ok());
        let real = least(&|m| save(m, None).is_ok_and(|w| !w.notes.iter().any(|n| matches!(n, SaveNote::OutlinesOverBudget { .. }))));
        assert!(rectangles < real, "{rectangles} {real}");
        let written = save(rectangles + (real - rectangles) / 2, None).unwrap_or_else(|e| panic!("{e}"));
        assert!(noted(&written), "{:?}", written.notes);
        crate::write::model::REFUSE_NEXT_FORMATS.set(true);
        assert!(!crate::write::model::REFUSE_NEXT_FORMATS.get(), "the first pass was read for its formatting");
    /// The step that stamps the positions of the members of the first shape, a group, of the drawing of `shapes` as the model writer writes it, with `room` bytes of memory left: what it said and cost.
    fn measure_members(shapes: Vec<Arc<Shape>>) -> impl Fn(u64) -> (Result<(), WriteError>, WriteWork) {
            let result = crate::write::member_places::stamp(&bytes, false, &doc, &report.index, &[], &defaults, &mut work);
            (result.map(|_| ()), work)
        }
    }

    /// **The read of the member positions is refused before it inflates a picture past its share of memory**, as a limit of the memory a save holds.
    #[test]
    fn the_read_of_the_member_positions_is_refused_before_it_inflates_a_picture_past_its_share() {
        let measure = measure_members(vec![grouped(2, 0), pictured(9)]);
        // Four megabytes of room: a third of what is left beside the parts is the read's share, less than the picture.
        let (result, work) = measure(PICTURE as u64);
        assert!(matches!(result, Err(WriteError::Limit { .. })), "a limit of the save's memory: {result:?}");
        result.unwrap();
    /// **Whatever memory is left, a refusal of the read of the member positions is a limit of the save's memory** and never the file's fault: the read is held to a share, and a cap that share lowered
    /// refuses as the memory does. A second pass held to less memory than the first then keeps the first file.
    #[test]
    fn a_read_of_the_member_positions_that_its_share_refuses_is_a_limit_of_the_saves_memory() {
        let measure = measure_members(vec![grouped(40, 30)]);
        let (mut room, mut refusals) = (1_024u64, 0);
                Ok(()) => break,
                Err(WriteError::Limit { .. }) => refusals += 1,
                Err(other) => panic!("with {room} bytes: {other:?}"),
            }
            room += room / 16;
        }
        assert!(refusals > 10, "{refusals}");
}
