use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Page, Row, Section, ShapeType, Value};

use super::*;
use crate::write::write_counted;
use crate::{OriginalPackage, SaveNote, read, write_with};

/// The bytes of the pictures the tests below hold: four megabytes of a bitmap that deflates far (every 256 bytes, 16 that do not and 240 zeros), so that the file that holds it is a fraction of it.
const PICTURE: usize = 4 << 20;


/// A shape's `ID` and its rows, each by its type with its cells and their values.
type ShapeRows = (u32, Vec<(String, Vec<(String, String)>)>);

fn cell(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

/// A shape whose one section is a move and a row of `kind`; a `PolylineTo` row has `points` points in its constructor.
fn shape(id: u32, kind: &str, points: usize) -> Arc<Shape> {
    let mut shape = Shape::new(id);
    let mut sheet = Sheet::default();
    let mut section = Section::new("Geometry", Some(0));
    let mut first = Row { row_type: Some(Arc::from("MoveTo")), ix: Some(1), ..Row::default() };
    first.cells.insert(CellName::new("X"), cell("0"));
    first.cells.insert(CellName::new("Y"), cell("0"));
    let mut second = Row { row_type: Some(Arc::from(kind)), ix: Some(2), ..Row::default() };
    second.cells.insert(CellName::new("X"), cell("1"));
    second.cells.insert(CellName::new("Y"), cell("1"));
    if kind == "PolylineTo" {
        second.cells.insert(CellName::new("A"), cell(&format!("POLYLINE(0,0{})", ",0.5,0.5".repeat(points))));
    }
    section.rows.push(Arc::new(first));
    section.rows.push(Arc::new(second));
    sheet.sections.push(Arc::new(section));
    shape.sheet = Arc::new(sheet);
    Arc::new(shape)
}

fn drawing(pages: &[Vec<Arc<Shape>>]) -> Document {
    let mut doc = Document::new_blank();
    let made: Vec<Arc<Page>> = pages
        .iter()
        .enumerate()
        .map(|(i, shapes)| {
            let mut page = Page::new(u32::try_from(i).unwrap(), "Page");
            let mut sheet = (*page.sheet).clone();
            sheet.cells.insert(CellName::new("PageWidth"), cell("11"));
            sheet.cells.insert(CellName::new("PageHeight"), cell("8.5"));
            page.sheet = Arc::new(sheet);
            for s in shapes {
                page.shapes.push(Arc::clone(s));
            }
            Arc::new(page)
        })
        .collect();
    doc.pages = diacraft_doc::SharedVec::from_vec(made);
    doc
}

fn limits(max_items: usize) -> Limits {
    Limits { max_items, ..Limits::default() }
}

#[test]
fn a_path_point_is_a_row_and_two_cells_by_the_readers_own_figures() {
    // The figure the reader's refusal words give.
    assert_eq!(ITEMS_PER_POINT, 29);
}

#[test]
fn the_shapes_in_page_order_get_their_outlines_until_the_room_is_used_and_all_after_it_do_not() {
    let doc = drawing(&[(1..=10).map(|id| shape(id, "PolylineTo", 100)).collect(), (1..=10).map(|id| shape(id, "PolylineTo", 100)).collect()]);
    let shapes = polylines(&doc);
    assert_eq!(shapes.len(), 20);
    assert_eq!(past(&shapes, 0).len(), 20);
}

#[test]
fn a_big_shape_that_does_not_fit_closes_the_budget_for_the_small_ones_after_it() {
    let doc = drawing(&[vec![shape(1, "PolylineTo", 10), shape(2, "PolylineTo", 10_000), shape(3, "PolylineTo", 10)]]);
    assert_eq!(past(&polylines(&doc), 40_000), [(0, 2), (0, 3)].into_iter().collect());
}

#[test]
fn a_member_of_a_group_is_counted_after_its_group_and_rows_of_other_kinds_are_not_listed() {
    let mut group = Shape::new(1);
    group.children.push(shape(2, "PolylineTo", 100));
    group.children.push(shape(3, "PolylineTo", 100));
    let mut shapes: Vec<Arc<Shape>> = vec![Arc::new(group)];
    shapes.extend((4..=1_000).map(|id| shape(id, "LineTo", 0)));
    assert!(polylines(&drawing(&[(1..=100).map(|id| shape(id, "LineTo", 0)).collect()])).is_empty());
}

#[test]
fn a_small_drawing_surely_fits_and_the_room_is_what_the_rectangles_leave() {
    let doc = drawing(&[vec![shape(1, "PolylineTo", 100)]]);
    let shapes = polylines(&doc);
    assert!(surely_fits(&doc, &shapes, &limits(1_000_000)));
}

#[test]
fn only_a_refusal_of_the_items_is_one() {
    let what = LimitKind::Items.what();
    assert!(items_refusal(&WriteError::Limit { what, max: 1 }));
    assert!(items_refusal(&WriteError::SelfCheck(format!("the file made does not read again: the package holds more than 5 {what}"))));
    assert!(!items_refusal(&WriteError::Limit { what: LimitKind::Cells.what(), max: 1 }));
    assert!(!items_refusal(&WriteError::SelfCheck("the file made does not read again: zip".to_owned())));
    assert!(!items_refusal(&WriteError::Unsupported("a thing")));
}

/// **An ordinary save pays nothing**: a drawing of ten shapes with polylines is written once, with no write made to measure it and no read of one. A drawing past the cheap count is written
/// with rectangles and read once, and no more.
#[test]
fn an_ordinary_drawing_is_written_once_and_a_big_one_is_measured_once() {
    let doc = drawing(&[(1..=10).map(|id| framed(id, f64::from(id) * 0.5, 30)).collect()]);
    let mut work = WriteWork::default();
    let written = write_counted(&doc, None, &WriteOptions::default(), &mut work).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((work.outline_trials, work.outline_reads), (0, 0), "no write to measure and no read of one");
    assert!(!written.notes.iter().any(|n| matches!(n, SaveNote::OutlinesOverBudget { .. })), "{:?}", written.notes);
    let options = WriteOptions { limits: limits(60_000), ..WriteOptions::default() };
    let doc = drawing(&[(1..=12).map(|id| framed(id, f64::from(id) * 0.5, 300)).collect()]);
    let mut work = WriteWork::default();
    write_counted(&doc, None, &options, &mut work).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((work.outline_trials, work.outline_reads), (1, 1), "one write of rectangles and one read of it");
}

/// A shape 2 by 1 inches at (`x`, 4) with its frame and one section of a polyline of `points` points back to its start.
fn framed(id: u32, x: f64, points: usize) -> Arc<Shape> {
    let mut made = (*shape(id, "PolylineTo", points)).clone();
    let mut sheet = (*made.sheet).clone();
    for (name, v) in [("PinX", x), ("PinY", 4.0), ("Width", 2.0), ("Height", 1.0), ("LocPinX", 1.0), ("LocPinY", 0.5)] {
        sheet.cells.insert(CellName::new(name), cell(&v.to_string()));
    }
    made.sheet = Arc::new(sheet);
    Arc::new(made)
}
fn geometry_rows(doc: &Document) -> Vec<ShapeRows> {
    doc.pages
        .iter()
        .flat_map(|p| p.shapes.iter())
        .map(|s| {
            let rows = s
                .sheet
                .sections
                .iter()
                .filter(|x| x.name.as_str() == "Geometry")
                .flat_map(|x| x.rows.iter())
                .map(|r| {
                    let mut cells: Vec<(String, String)> = r
                        .cells
                        .iter()
                        .map(|(n, c)| (n.as_str().to_owned(), c.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default()))
                        .collect();
                    cells.sort();
                    (r.row_type.as_deref().unwrap_or_default().to_owned(), cells)
                })
                .collect();
            (s.id, rows)
        })
        .collect()
}

/// **A save whose outlines are more than a read takes is not refused**: the shapes after the room is used are rectangles, each with its note, one note says how many, the file reads back
/// under the same limits with every row as it was, and a drawing within the room has neither note.
#[test]
fn a_save_past_the_reads_items_writes_the_shapes_after_the_room_as_rectangles_and_says_how_many() {
    let doc = drawing(&[(1..=12).map(|id| framed(id, f64::from(id) * 0.5, 300)).collect()]);
    let options = WriteOptions { limits: limits(60_000), ..WriteOptions::default() };
    let written = write_with(&doc, None, &options).unwrap_or_else(|e| panic!("{e}"));
    let rectangles = written.notes.iter().filter(|n| matches!(n, SaveNote::OutlineApproximated { .. })).count();
    assert!(rectangles > 0 && rectangles < 12, "{:?}", written.notes);
    let counts: Vec<&SaveNote> = written.notes.iter().filter(|n| matches!(n, SaveNote::OutlinesOverBudget { .. })).collect();
    assert_eq!(counts, [&SaveNote::OutlinesOverBudget { shapes: rectangles }], "{:?}", written.notes);
    assert_eq!(written.notes.first(), counts.first().copied(), "a caller that shows the first of the notes shows it: {:?}", written.notes);
    let (back, _) = read(&written.bytes, &options.limits).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(geometry_rows(&back), geometry_rows(&doc), "every row comes back, a rectangle's too");
    assert_eq!(write_with(&doc, None, &options).unwrap().bytes, written.bytes, "the choice is the same at every save");
    let roomy = write_with(&doc, None, &WriteOptions { limits: limits(2_000_000), ..WriteOptions::default() }).unwrap();
    assert!(
        roomy.notes.iter().all(|n| !matches!(n, SaveNote::OutlineApproximated { .. } | SaveNote::OutlinesOverBudget { .. })),
        "{:?}",
        roomy.notes
    );
}

/// **A drawing whose cells take much of a read** (each shape holds 100 user cells, each a formula of its own, as the art of a stencil holds formulas that name its group) and whose outlines
/// would fit by an estimate of an item or four for each thing the model holds: a read charges each formula by the nodes of its parse and reads a shape's data back besides the path, so the
/// save must go by what a read takes, or it makes a file it cannot read and is refused.
#[test]
fn a_save_whose_formulas_take_much_of_the_read_is_not_refused() {
    let formulas = |made: Arc<Shape>, id: u32| {
        let mut made = (*made).clone();
        let mut sheet = (*made.sheet).clone();
        let mut section = Section::new("User", None);
        for i in 0..100 {
            let mut r = Row { name: Some(Arc::from(format!("R{i}").as_str())), ..Row::default() };
            let formula = format!("MIN({i},{id})+MAX(3,4)*IF({i}>0,2,3)-ABS({id}-{i})");
            r.cells.insert(CellName::new("Value"), Cell::read(Some(&formula), Some("1"), None, None, &mut 1_000));
            section.rows.push(Arc::new(r));
        }
        sheet.sections.push(Arc::new(section));
        made.sheet = Arc::new(sheet);
        Arc::new(made)
    };
    let doc = drawing(&[(1..=12).map(|id| formulas(framed(id, f64::from(id) * 0.5, 300), id)).collect()]);
    let options = WriteOptions { limits: limits(170_000), ..WriteOptions::default() };
    let written = write_with(&doc, None, &options).unwrap_or_else(|e| panic!("{e}"));
    let (_, report) = read(&written.bytes, &options.limits).unwrap_or_else(|e| panic!("{e}"));
    eprintln!(
        "items {} over {:?}",
        report.work.items,
        written.notes.iter().filter(|n| matches!(n, SaveNote::OutlinesOverBudget { .. })).collect::<Vec<_>>()
    );
}

/// **A drawing the cheap count passes and a read refuses** (formulas of long sums, which a read charges by every node of their parse, far past three times the figures) is measured after all, and
#[test]
fn a_drawing_the_cheap_count_passes_and_a_read_refuses_is_measured_after_all() {
    let long = |made: Arc<Shape>, id: u32| {
        let mut made = (*made).clone();
        let mut sheet = (*made.sheet).clone();
        let mut section = Section::new("User", None);
        for i in 0..100 {
            let mut r = Row { name: Some(Arc::from(format!("R{i}").as_str())), ..Row::default() };
            let formula = format!("{}+{i}+{id}", ["1"; 30].join("+"));
            r.cells.insert(CellName::new("Value"), Cell::read(Some(&formula), Some("1"), None, None, &mut 1_000));
            section.rows.push(Arc::new(r));
        }
        sheet.sections.push(Arc::new(section));
        made.sheet = Arc::new(sheet);
        Arc::new(made)
    };
}

#[test]
fn the_count_note_is_told_in_the_singular_and_the_plural() {
    let one = SaveNote::OutlinesOverBudget { shapes: 1 }.to_string();
    assert!(one.starts_with("1 outline is written as a rectangle "), "{one}");
    let many = SaveNote::OutlinesOverBudget { shapes: 154 }.to_string();
    assert!(many.starts_with("154 outlines are written as rectangles "), "{many}");
    assert_eq!(SaveNote::OutlinesOverBudget { shapes: 1 }.class(), "outlines_over_budget");
}

/// The read that measures is held as the other reads of what a save made are: a file past a fifth of the memory a save may hold is not read, nor is one when the bytes a save may scan are used up,
/// nor one the memory left beside it cannot hold; a read that is made is charged to the bytes scanned.
#[test]
fn the_read_that_measures_is_held_to_the_memory_and_the_bytes_a_save_may_take() {
    let doc = drawing(&[(1..=4).map(|id| framed(id, f64::from(id) * 0.5, 30)).collect()]);
    let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    let defaults = Limits::default();
    let mut work = WriteWork::default();
    let items = items_of_a_read(&bytes, &defaults, &mut work).expect("an ordinary file is read");
    assert!(items > 0);
    assert_eq!((work.scan_bytes, work.outline_reads), (bytes.len() as u64, 1), "charged to the bytes scanned");

    let mut work = WriteWork::default();
    let small = Limits { max_write_memory: bytes.len() as u64 * 5 - 1, ..Limits::default() };
    assert_eq!(items_of_a_read(&bytes, &small, &mut work), None, "past a fifth of the memory");
    assert_eq!(work.outline_reads, 0, "not read");

    let mut work = WriteWork { scan_bytes: defaults.max_write_bytes, ..WriteWork::default() };
    assert_eq!(items_of_a_read(&bytes, &defaults, &mut work), None, "no bytes left to scan");
    assert_eq!(work.outline_reads, 0, "not read");

    let mut work = WriteWork { memory_room: bytes.len() as u64 + 640, ..WriteWork::default() };
    assert_eq!(items_of_a_read(&bytes, &defaults, &mut work), None, "ten items are all the memory left holds");
}

/// **A read inflates every picture the drawing names, whatever the media budget** (CodeRabbit s3-05 #3), so the room the measuring read is given must hold each at its whole size: a room that holds the
/// parts, the model and no more than the media budget is not room enough, and the read is not made.
#[test]
fn the_read_that_measures_takes_every_picture_it_inflates_from_the_memory_left() {
    use diacraft_doc::{ForeignData, Media, RawAttrs};
    const PICTURE: usize = 4 << 20;
    const BUDGET: u64 = 1_000;
    const SPARE: u64 = 2 << 20;
    // Bytes that do not deflate far, after the signature of a PNG.
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    while png.len() < PICTURE {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        png.push((x >> 24) as u8);
    }
    let mut picture = (*framed(1, 2.0, 0)).clone();
    picture.kind = ShapeType::Foreign;
    Arc::make_mut(&mut picture.sheet).sections.clear();
    let media = Media { part: Arc::from("pic.png"), content_type: Arc::from("image/png"), bytes: Arc::from(png) };
    picture.foreign = Some(Arc::new(ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]),
        picture: Some(Arc::new(media)),
        ..ForeignData::default()
    }));
    let bytes = write_with(&drawing(&[vec![Arc::new(picture)]]), None, &WriteOptions::default()).unwrap().bytes;
    let defaults = Limits::default();
    let opened = crate::package::open(&bytes, &defaults, &mut diacraft_container::Work::default()).unwrap();
    let parts: u64 = opened.archive.entries().iter().filter(|e| !e.folder && e.name.ends_with(".xml")).map(|e| e.size).sum();
    let held: u64 = opened.archive.entries().iter().filter(|e| !e.folder && !e.name.ends_with(".xml")).map(|e| e.size).sum();
    assert!(held >= PICTURE as u64, "the file holds the picture: {held}");
    let small = Limits { max_media_bytes: BUDGET, ..Limits::default() };
    let room = bytes.len() as u64 + parts + BUDGET + SPARE;
    let mut work = WriteWork { memory_room: room, ..WriteWork::default() };
    assert_eq!(items_of_a_read(&bytes, &small, &mut work), None);
    assert_eq!(work.outline_reads, 0, "not started: the room holds the media budget and not the picture the read inflates");
    // With room for the picture too the read is started, and the picture past the budget is then its own refusal.
    let mut work = WriteWork { memory_room: room + held, ..WriteWork::default() };
    assert_eq!(items_of_a_read(&bytes, &small, &mut work), None);
    assert_eq!(work.outline_reads, 1, "started");
    // With a media budget that takes the picture, the same room reads the file.
    let mut work = WriteWork { memory_room: room + held, ..WriteWork::default() };
    assert!(items_of_a_read(&bytes, &defaults, &mut work).is_some());
}

/// **The caps hold over all the writes of a save**: what a measured save cost holds what both its writes and the read between them cost.
#[test]
fn the_counters_of_a_measured_save_hold_what_all_its_writes_took() {
    let doc = drawing(&[(1..=12).map(|id| framed(id, f64::from(id) * 0.5, 300)).collect()]);
    let options = WriteOptions { limits: limits(60_000), ..WriteOptions::default() };
    let mut work = WriteWork::default();
    let written = write_counted(&doc, None, &options, &mut work).unwrap();
    assert_eq!(work.outline_trials, 1);
    let past = written.notes.iter().find_map(|n| if let SaveNote::OutlinesOverBudget { shapes } = n { Some(*shapes) } else { None }).unwrap();
    // The second write alone, and the first alone: the same shapes as rectangles, with no measure.
    let alone = |rectangles: usize| {
        let over: HashSet<(usize, u32)> = polylines(&doc).iter().rev().take(rectangles).map(|s| (s.0, s.1)).collect();
        let mut work = WriteWork { outline_known: Some(Arc::new(over)), ..WriteWork::default() };
        let written = write_counted(&doc, None, &options, &mut work).unwrap();
        (work, written.bytes.len() as u64)
    };
    let (second, _) = alone(past);
    let (_, first_len) = alone(12);
    assert!(work.scan_bytes > second.scan_bytes + first_len, "{} against {} and a read of {first_len}", work.scan_bytes, second.scan_bytes);
    assert!(work.bytes_copied > second.bytes_copied, "{} against {}", work.bytes_copied, second.bytes_copied);
}

/// A save whose second write runs past what the first left of the bytes a save may take gives the rectangles it made, and is not refused.
#[test]
fn a_second_write_past_the_caps_gives_the_rectangles() {
    let doc = drawing(&[(1..=12).map(|id| framed(id, f64::from(id) * 0.5, 300)).collect()]);
    let options = WriteOptions { limits: limits(60_000), ..WriteOptions::default() };
    let mut all = WriteWork::default();
    write_counted(&doc, None, &options, &mut all).unwrap();
    let most = all.scan_bytes.max(all.bytes_copied) - 1;
    let options = WriteOptions { limits: Limits { max_write_bytes: most, ..limits(60_000) }, ..WriteOptions::default() };
    let mut work = WriteWork::default();
    let written = write_counted(&doc, None, &options, &mut work).unwrap_or_else(|e| panic!("{e}"));
    assert!(work.scan_bytes <= most && work.bytes_copied <= most, "{} {} within {most}", work.scan_bytes, work.bytes_copied);
    assert!(written.notes.contains(&SaveNote::OutlinesOverBudget { shapes: 12 }), "{:?}", written.notes);
}

#[test]
fn the_write_after_the_measure_may_hold_less_by_what_the_rectangles_take() {
    let options = WriteOptions::default();
    let held = beside(&options, 1_000, 10);
    assert_eq!(held.limits.max_write_memory, options.limits.max_write_memory - 1_000 - 10 * WALK_BYTES);
    assert_eq!(held.limits.max_write_bytes, options.limits.max_write_bytes, "the other limits stay");
    assert!(past_what_a_save_may_take(&WriteError::Limit { what: LimitKind::Cells.what(), max: 1 }));
    assert!(past_what_a_save_may_take(&WriteError::SelfCheck(format!(
        "the part made does not scan: {}",
        WriteError::Limit { what: "bytes", max: 1 }
    ))));
    assert!(!past_what_a_save_may_take(&WriteError::SelfCheck("the file made does not read again: zip".to_owned())));
    assert!(!past_what_a_save_may_take(&WriteError::Unsupported("a thing")));
}

/// A group of `members` shapes with polylines of `points` points, each member's `PinX` a formula of the group's width, as the art of a stencil's master is.
fn grouped(members: u32, points: usize) -> Arc<Shape> {
    let mut group = (*framed(1, 4.0, 0)).clone();
    group.kind = ShapeType::Group;
    let mut sheet = (*group.sheet).clone();
    sheet.sections.clear();
    group.sheet = Arc::new(sheet);
    for id in 2..2 + members {
        let mut member = (*framed(id, 1.0, points)).clone();
        let mut sheet = (*member.sheet).clone();
        sheet.cells.insert(CellName::new("PinX"), Cell::with_formula("Sheet.1!Width*0.5", Some(Value::from_text("1"))));
        member.sheet = Arc::new(sheet);
        group.children.push(Arc::new(member));
    }
    Arc::new(group)
}

    };
    let least = |saves: &dyn Fn(u64) -> bool| {
        let (mut no, mut yes) = (0u64, Limits::default().max_write_memory);
        while yes - no > 1 {
            let mid = no + (yes - no) / 2;
            if saves(mid) { yes = mid } else { no = mid }
        }
        yes
    };
}

/// **The read is held to one room for all it holds at once**: the model, the tree it parses and the parts it inflates. Where each of them fits the memory left alone and they do not together, the
/// file is not read.
#[test]
fn the_read_that_measures_shares_the_memory_left_among_what_it_holds_at_once() {
    let doc = drawing(&[(1..=4).map(|id| framed(id, f64::from(id) * 0.5, 300)).collect()]);
    let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    let defaults = Limits::default();
    let (_, report) = read(&bytes, &defaults).unwrap();
    let model = report.work.items * index::ITEM_BYTES;
    let tree = report.index.read_cost().tree_nodes * index::TREE_NODE_BYTES;
    let parts = report.index.read_cost().inflated_bytes;
    let largest = model.max(tree).max(parts);
    assert!(model + tree + parts > largest + 1, "{model} {tree} {parts}");
    let mut work = WriteWork { memory_room: bytes.len() as u64 + largest + 1, ..WriteWork::default() };
    assert_eq!(items_of_a_read(&bytes, &defaults, &mut work), None, "{model} {tree} {parts} do not fit {largest} together");
    let mut work = WriteWork { memory_room: bytes.len() as u64 + 4 * (model + tree + parts), ..WriteWork::default() };
    assert_eq!(items_of_a_read(&bytes, &defaults, &mut work), Some(report.work.items), "four times what they take holds them");
}

/// **A save that measures its outlines and stamps its retyped words measures once**: the second pass takes the rectangles the first chose.
#[test]
fn the_pass_that_stamps_retyped_words_measures_the_outlines_no_second_time() {
    use diacraft_doc::{Text, TextPart};
    let defaults = Limits::default();
    let words = |doc: &mut Document, text: &str| {
        let shape = Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(12).unwrap();
        Arc::make_mut(shape).text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Default::default() }));
    };
    let over = |bytes: &[u8], edit: &dyn Fn(&mut Document), options: &WriteOptions, work: &mut WriteWork| {
        let (mut doc, report) = read(bytes, &defaults).unwrap();
        edit(&mut doc);
        write_counted(&doc, Some(&OriginalPackage { bytes, index: &report.index }), options, work).unwrap().bytes
    };
    let mut shapes: Vec<_> = (1..=12).map(|id| framed(id, f64::from(id) * 0.5, 300)).collect();
    shapes.push(framed(13, 8.0, 0));
    let mut doc = drawing(&[shapes]);
    words(&mut doc, "one");
    // The outlines of these shapes do not surely fit a read of 60,000 items, at any of the saves.
    let tight = WriteOptions { limits: limits(60_000), ..WriteOptions::default() };
    let first = write_with(&doc, None, &tight).unwrap().bytes;
    // The text is given a colour formula, which rides in DiaCraft's data; a later change of that data stamps the rows with the formatting of the markup.
    let coloured = |doc: &mut Document| {
        let shape = Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(12).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells.insert(CellName::new("Color"), Cell::read(Some("RGB(200,30,30)"), Some("#c81e1e"), None, None, &mut 1_000));
        let mut character = Section::new("Character", None);
        character.rows.push(Arc::new(row));
        sheet.sections.retain(|s| s.name.as_str() != "Character");
        sheet.sections.push(Arc::new(character));
    };
    let second = over(&first, &coloured, &tight, &mut WriteWork::default());
    let noted = |doc: &mut Document| {
        let shape = Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(12).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
        sheet.cells.insert(CellName::new("Comment"), Cell::constant(Value::from_text("noted")));
    };
    let stamped = over(&second, &noted, &tight, &mut WriteWork::default());
    let has_stamp = |bytes: &[u8]| {
        let package = crate::package::Package::read(bytes, &defaults).unwrap();
        String::from_utf8_lossy(package.part("content.xml").unwrap()).contains("fp-format")
    };
    assert!(has_stamp(&stamped), "the rows are stamped before the words are typed again");
    // The words are typed again.
    let mut work = WriteWork::default();
    let last = over(&stamped, &|doc| words(doc, "one and a half"), &tight, &mut work);
    assert!(has_stamp(&last), "the words typed again are stamped, so a second pass was made");
    assert_eq!((work.outline_trials, work.outline_reads), (1, 1), "one measure, whatever the number of passes");
    let (doc, _) = read(&last, &defaults).unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.get(12).unwrap();
    let character = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Character");
    assert!(
        character.is_some_and(|c| c.rows.iter().any(|r| r.cells.get("Color").is_some_and(|cell| format!("{cell:?}").contains("RGB(200,30,30)")))),
        "the formula of the retyped words is read back"
    );
}

/// A shape of `framed` that shows a bitmap of [`PICTURE`] bytes.
fn pictured(id: u32) -> Arc<Shape> {
    use diacraft_doc::{ForeignData, Media, RawAttrs};
    let mut bmp = b"BM".to_vec();
    let mut x = 0x2545_F491_4F6C_DD1Du64;
    while bmp.len() < PICTURE {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        bmp.push(if bmp.len() % 256 < 16 { (x >> 24) as u8 } else { 0 });
    }
    let mut picture = (*framed(id, 2.0, 0)).clone();
    picture.kind = ShapeType::Foreign;
    Arc::make_mut(&mut picture.sheet).sections.clear();
    let media = Media { part: Arc::from("pic.bmp"), content_type: Arc::from("image/bmp"), bytes: Arc::from(bmp) };
    picture.foreign = Some(Arc::new(ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]),
        picture: Some(Arc::new(media)),
        ..ForeignData::default()
    }));
    Arc::new(picture)
}

/// The first shape of the first page.
fn first_shape(doc: &mut Document) -> &mut Shape {
    Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap())
}

fn type_words(doc: &mut Document, text: &str) {
    use diacraft_doc::{Text, TextPart};
    first_shape(doc).text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Default::default() }));
}

/// The colour of the words, a formula, which the markup cannot say: the rows ride in DiaCraft's data.
fn colour_the_words(doc: &mut Document) {
    let sheet = Arc::make_mut(&mut first_shape(doc).sheet);
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(CellName::new("Color"), Cell::read(Some("RGB(200,30,30)"), Some("#c81e1e"), None, None, &mut 1_000));
    let mut character = Section::new("Character", None);
    character.rows.push(Arc::new(row));
    sheet.sections.retain(|s| s.name.as_str() != "Character");
    sheet.sections.push(Arc::new(character));
}

/// A drawing of a shape with coloured words and a picture, written with no file: the model writer carries the words' formatting.
fn words_and_a_picture() -> Document {
    let mut doc = drawing(&[vec![framed(1, 2.0, 0), pictured(2)]]);
    type_words(&mut doc, "one");
    colour_the_words(&mut doc);
    doc
}

/// Whether the rows of the file's carried text are stamped with the formatting its markup says: a second pass was made.
fn stamped(bytes: &[u8]) -> bool {
    let package = crate::package::Package::read(bytes, &Limits::default()).unwrap();
    String::from_utf8_lossy(package.part("content.xml").unwrap()).contains("fp-format")
}

/// Run `save` with the read of the file it makes refused, as one pass: what it made and cost.
fn one_pass(save: &dyn Fn(&WriteOptions, &mut WriteWork) -> Result<crate::Written, WriteError>) -> (crate::Written, WriteWork) {
    let mut work = WriteWork::default();
    let written = save(&WriteOptions::default(), &mut work).unwrap_or_else(|e| panic!("one pass: {e}"));
    (written, work)
}

/// A save into a file with a picture, after one that wrote its words' formatting beside DiaCraft's data: the save that types the words again makes a second pass.
fn a_save_into_a_file_that_types_words_again() -> impl Fn(&WriteOptions, &mut WriteWork) -> Result<crate::Written, WriteError> {
    let defaults = Limits::default();
    let over = move |bytes: &[u8], edit: &dyn Fn(&mut Document)| {
        let (mut doc, report) = read(bytes, &defaults).unwrap();
        edit(&mut doc);
        write_with(&doc, Some(&OriginalPackage { bytes, index: &report.index }), &WriteOptions::default()).unwrap().bytes
    };
    let first = write_with(&words_and_a_picture(), None, &WriteOptions::default()).unwrap().bytes;
    let noted = over(&first, &|doc| {
        Arc::make_mut(&mut first_shape(doc).sheet).cells.insert(CellName::new("Comment"), Cell::constant(Value::from_text("noted")));
    });
    assert!(stamped(&noted), "the rows are stamped before the words are typed again");
    move |options: &WriteOptions, work: &mut WriteWork| {
        let (mut doc, report) = read(&noted, &Limits::default()).unwrap();
        type_words(&mut doc, "one and a half");
        write_counted(&doc, Some(&OriginalPackage { bytes: &noted, index: &report.index }), options, work)
    }
}

/// **The read of the first file for its formatting is refused before it inflates a picture past its share of memory**: a read inflates every picture the drawing names
/// before it looks at the media budget, so a share that does not hold the pictures at their whole size must keep the read from starting. The first file is then kept, and nothing is refused.
#[test]
fn the_read_for_the_formatting_is_refused_before_it_inflates_a_picture_past_its_share() {
    let save = a_save_into_a_file_that_types_words_again();
    let (first, one) = one_pass(&save);
    let held = first.bytes.len() as u64;
    // What the first pass took of the memory it may hold, whatever that memory is.
    let took = Limits::default().max_write_memory - one.memory_room;
    assert!(held * 5 < (5 << 19), "the file is small beside the share: {held}");

    // A share of two and a half megabytes, three times past the file and a fifth of it, and less than the picture.
    let tight = WriteOptions { limits: Limits { max_write_memory: took + held + 3 * (5 << 19), ..Limits::default() }, ..WriteOptions::default() };
    let mut work = WriteWork::default();
    let written = save(&tight, &mut work).unwrap_or_else(|e| panic!("never a refusal: {e}"));
    assert_eq!((work.format_reads, work.reread_inflated), (0, 0), "not started: the picture is not inflated");
    assert!(!stamped(&written.bytes), "the first file is kept");

    // With room for the picture the read is made, and the second pass is held to what the first file leaves.
    let mut work = WriteWork::default();
    let written = save(&WriteOptions::default(), &mut work).unwrap();
    assert!(stamped(&written.bytes));
    assert_eq!(work.format_reads, 1);
    assert!(work.reread_inflated >= PICTURE as u64, "{}", work.reread_inflated);
    assert_eq!(work.memory_cap, Limits::default().max_write_memory - 2 * held, "the first file is held beside the second pass");
}

/// **The model writer's second pass is held to the memory the first file leaves**, as a save into a file's is: the first file is held beside it.
#[test]
fn the_model_writers_second_pass_may_hold_less_by_what_the_first_file_takes() {
    let doc = words_and_a_picture();
    let save = |options: &WriteOptions, work: &mut WriteWork| write_counted(&doc, None, options, work);
    let (first, one) = one_pass(&save);
    let held = first.bytes.len() as u64;
    assert_eq!(one.memory_cap, Limits::default().max_write_memory, "one pass has all of it");
    let mut work = WriteWork::default();
    let written = save(&WriteOptions::default(), &mut work).unwrap();
    assert!(stamped(&written.bytes), "a second pass was made");
    assert_eq!(work.memory_cap, Limits::default().max_write_memory - 2 * held);
}

    let bytes = write_with(&drawing(&[shapes]), None, &WriteOptions::default()).unwrap().bytes;
    let defaults = Limits::default();
    let (doc, report) = read(&bytes, &defaults).unwrap();
    let group = doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    move |room: u64| {
        let mut work = WriteWork { member_positions: true, memory_room: room, memory_cap: room, ..WriteWork::default() };
        work.member_group_edits.insert((0, group));
    assert_eq!((work.member_reads, work.reread_inflated), (0, 0), "not started: the picture is not inflated");
    // With room for the picture the read is made.
    let (result, work) = measure(64 << 20);
    assert_eq!(work.member_reads, 1);
    assert!(work.reread_inflated >= PICTURE as u64, "{}", work.reread_inflated);
}

    loop {
        assert!(room < 1 << 28, "the read is never made");
        match measure(room).0 {
}

/// **The read of the first file for its formatting is charged to the bytes a save may scan, before it starts**.
#[test]
fn the_read_for_the_formatting_is_charged_to_the_bytes_scanned() {
    let doc = words_and_a_picture();
    let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    let defaults = Limits::default();
    let mut work = WriteWork::default();
    assert!(crate::write::model::formats_of(&bytes, &doc, &defaults, &mut work).is_some());
    assert_eq!((work.format_reads, work.scan_bytes), (1, bytes.len() as u64));
    // No bytes left to scan: the file is not read.
    let mut work = WriteWork { scan_bytes: defaults.max_write_bytes, ..WriteWork::default() };
    assert!(crate::write::model::formats_of(&bytes, &doc, &defaults, &mut work).is_none());
    assert_eq!(work.format_reads, 0);
}

/// The same over a whole save, of each writer: one with no bytes left for the read of the file its first pass made keeps that file, with no read.
#[test]
fn a_save_with_no_bytes_left_to_read_its_first_file_keeps_it() {
    let model = words_and_a_picture();
    let from_model = |options: &WriteOptions, work: &mut WriteWork| write_counted(&model, None, options, work);
    let into_a_file = a_save_into_a_file_that_types_words_again();
    for (case, save) in [
        ("the model writer", &from_model as &dyn Fn(&WriteOptions, &mut WriteWork) -> Result<crate::Written, WriteError>),
        ("a save into a file", &into_a_file),
    ] {
        let (first, one) = one_pass(save);
        let cap = one.scan_bytes + first.bytes.len() as u64 - 1;
        assert!(one.bytes_copied.max(one.attribute_bytes).max(one.checked_name_bytes) <= cap, "{case}: one pass fits the cap");
        let tight = WriteOptions { limits: Limits { max_write_bytes: cap, ..Limits::default() }, ..WriteOptions::default() };
        let mut work = WriteWork::default();
        let written = save(&tight, &mut work).unwrap_or_else(|e| panic!("{case}: never a refusal: {e}"));
        assert_eq!((work.format_reads, work.scan_bytes), (0, one.scan_bytes), "{case}");
        assert!(!stamped(&written.bytes), "{case}: the first file is kept");
        assert_eq!(written.work.scan_bytes, work.scan_bytes, "{case}");
    }
}
