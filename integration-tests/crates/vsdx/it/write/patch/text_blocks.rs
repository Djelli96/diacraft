//! The text block of a shape is written whole. A program that opens the file reads a `Text Transform` cell that is missing beside others as 0, so a block that
//! holds a height and no width is 0 wide there and puts one letter on a line, where DiaCraft reads each missing cell as the formula of its own.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, Shape};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use diacraft_vsdx::{OriginalBytes, WriteOptions, Written, read, write_with};

const PAGE_XML: &str = concat!("/vis", "io/pages/page1.xml");
const MASTER_XML: &str = concat!("/vis", "io/masters/master1.xml");

/// The seven cells of a text block, the angle last.
const BLOCK: [&str; 7] = ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtAngle"];

/// Master 1: a card of 2 by 1 whose title (shape 6, 2 by 0.5) says how high its text is and where the text stands, and not how wide it is. Shape 7, the picture's
/// frame, holds no cell of a text block, and shape 8 holds all but the angle.
const CARD: &str = concat!(
    r#"<Shape ID="5" Type="Group"><Cell N="PinX" V="1" U="IN"/><Cell N="PinY" V="0.5" U="IN"/><Cell N="Width" V="2" U="IN"/><Cell N="Height" V="1" U="IN"/><Shapes>"#,
    r#"<Shape ID="6" Type="Shape"><Cell N="PinX" V="1" U="IN" F="Sheet.5!Width*0.5"/><Cell N="PinY" V="0.25" U="IN"/><Cell N="Width" V="2" U="IN" F="Sheet.5!Width*1"/><Cell N="Height" V="0.5" U="MM"/>"#,
    r#"<Cell N="TxtHeight" V="0.2" U="IN" F="Height*0.4"/><Cell N="TxtPinY" V="0.5" U="IN" F="Height*1"/><Cell N="TxtLocPinY" V="0.2" U="IN" F="TxtHeight*1"/><Text>Title</Text></Shape>"#,
    r#"<Shape ID="7" Type="Shape"><Cell N="Width" V="0.5" U="IN"/><Cell N="Height" V="0.5" U="IN"/></Shape>"#,
    r#"<Shape ID="8" Type="Shape"><Cell N="Width" V="1" U="IN"/><Cell N="Height" V="1" U="IN"/><Cell N="TxtWidth" V="0.8" U="IN"/><Cell N="TxtHeight" V="0.3" U="IN"/><Cell N="TxtPinX" V="0.5" U="IN"/><Cell N="TxtPinY" V="0.5" U="IN"/><Cell N="TxtLocPinX" V="0.4" U="IN"/><Cell N="TxtLocPinY" V="0.15" U="IN"/></Shape>"#,
    r#"</Shapes></Shape>"#,
);

/// Master 2: a plain box of 2 by 1 that says nothing of its text block.
const PLAIN: &str = r#"<Shape ID="5" Type="Shape"><Cell N="PinX" V="1" U="IN"/><Cell N="PinY" V="0.5" U="IN"/><Cell N="Width" V="2" U="IN"/><Cell N="Height" V="1" U="IN"/><Text>Box</Text></Shape>"#;

/// Page 1. Shapes 1 (members 2 to 4) and 11 (members 12 to 14) are cards, the second 3 wide. Shape 21 is a plain box; 22 one whose text pin was moved; 23 a shape of no
/// master with a text angle and nothing else; 24 one with no cell of a block; 25 one whose width is no number.
const SHAPES: &str = concat!(
    r#"<Shape ID="1" Type="Group" Master="1"><Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Shapes><Shape ID="2" MasterShape="6"/><Shape ID="3" MasterShape="7"/><Shape ID="4" MasterShape="8"/></Shapes></Shape>"#,
    r#"<Shape ID="11" Type="Group" Master="1"><Cell N="PinX" V="6"/><Cell N="PinY" V="2"/><Cell N="Width" V="3" U="IN"/><Shapes>"#,
    r#"<Shape ID="12" MasterShape="6"><Cell N="PinX" V="1.5" U="IN" F="Inh"/><Cell N="Width" V="3" U="IN" F="Inh"/></Shape><Shape ID="13" MasterShape="7"/><Shape ID="14" MasterShape="8"/></Shapes></Shape>"#,
    r#"<Shape ID="21" Type="Shape" Master="2"><Cell N="PinX" V="2"/><Cell N="PinY" V="5"/></Shape>"#,
    r#"<Shape ID="22" Type="Shape" Master="2"><Cell N="PinX" V="6"/><Cell N="PinY" V="5"/><Cell N="Width" V="1.5" U="IN"/><Cell N="TxtPinY" V="-0.2" U="IN" F="Height*-0.2"/></Shape>"#,
    r#"<Shape ID="23" Type="Shape"><Cell N="PinX" V="2"/><Cell N="PinY" V="7"/><Cell N="Width" V="0.3" U="CM"/><Cell N="Height" V="0.7"/><Cell N="TxtAngle" V="1.5" U="DEG"/></Shape>"#,
    r#"<Shape ID="24" Type="Shape"><Cell N="PinX" V="6"/><Cell N="PinY" V="7"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/></Shape>"#,
    r#"<Shape ID="25" Type="Shape"><Cell N="PinX" V="9"/><Cell N="PinY" V="7"/><Cell N="Width" V="wide"/><Cell N="Height" V="1"/><Cell N="TxtHeight" V="0.5" U="IN"/></Shape>"#,
);

/// Four shapes of no master, 2 by 1 inches: shape 31 states only how wide its text block is, 32 only where the pin of the block stands in it, 33 only the angle, and 34 all but the angle.
const LONE: &str = concat!(
    r#"<Shape ID="31" Type="Shape"><Cell N="Width" V="2" U="IN"/><Cell N="Height" V="1" U="IN"/><Cell N="TxtWidth" V="1.2" U="IN"/></Shape>"#,
    r#"<Shape ID="32" Type="Shape"><Cell N="Width" V="2" U="IN"/><Cell N="Height" V="1" U="IN"/><Cell N="TxtLocPinX" V="0.3" U="IN"/><Cell N="TxtLocPinY" V="0.1" U="IN"/></Shape>"#,
    r#"<Shape ID="33" Type="Shape"><Cell N="Width" V="2" U="IN"/><Cell N="Height" V="1" U="IN"/><Cell N="TxtAngle" V="0.5" U="DEG"/></Shape>"#,
    r#"<Shape ID="34" Type="Shape"><Cell N="Width" V="2" U="IN"/><Cell N="Height" V="1" U="IN"/><Cell N="TxtWidth" V="1.6" U="IN"/><Cell N="TxtHeight" V="0.4" U="IN"/><Cell N="TxtPinX" V="1" U="IN"/><Cell N="TxtPinY" V="0.5" U="IN"/><Cell N="TxtLocPinX" V="0.8" U="IN"/><Cell N="TxtLocPinY" V="0.2" U="IN"/></Shape>"#,
);

/// The plain box of master 2, which says nothing of its text block, with a height of the shape's own.
const OWN_HEIGHT: &str =
    r#"<Shape ID="41" Type="Shape" Master="2"><Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="TxtHeight" V="0.25" U="IN"/></Shape>"#;

/// Master 1 as a box whose shape says how high its text block is and where its pin stands, and nothing else of it.
const PART_CARD: &str = r#"<Shape ID="5" Type="Shape"><Cell N="PinX" V="1" U="IN"/><Cell N="PinY" V="0.5" U="IN"/><Cell N="Width" V="2" U="IN"/><Cell N="Height" V="1" U="IN"/><Cell N="TxtPinY" V="0.2" U="IN"/><Cell N="TxtHeight" V="0.3" U="IN"/><Text>Box</Text></Shape>"#;

/// An instance of master 1 that says nothing of its block.
const SILENT: &str = r#"<Shape ID="51" Type="Shape" Master="1"><Cell N="PinX" V="2"/><Cell N="PinY" V="2"/></Shape>"#;

/// Master 1 as a box whose shape states the whole of its block.
const WHOLE_CARD: &str = r#"<Shape ID="5" Type="Shape"><Cell N="PinX" V="1" U="IN"/><Cell N="PinY" V="0.5" U="IN"/><Cell N="Width" V="2" U="IN"/><Cell N="Height" V="1" U="IN"/><Cell N="TxtPinX" V="1" U="IN"/><Cell N="TxtPinY" V="0.5" U="IN"/><Cell N="TxtWidth" V="1.8" U="IN"/><Cell N="TxtHeight" V="0.6" U="IN"/><Cell N="TxtLocPinX" V="0.9" U="IN"/><Cell N="TxtLocPinY" V="0.3" U="IN"/><Cell N="TxtAngle" V="0"/><Text>Box</Text></Shape>"#;

/// Two instances of [`WHOLE_CARD`]: one that states nothing of the block, and one that moves the pin of it.
const WHOLE_SHAPES: &str = concat!(
    r#"<Shape ID="61" Type="Shape" Master="1"><Cell N="PinX" V="2"/><Cell N="PinY" V="2"/></Shape>"#,
    r#"<Shape ID="62" Type="Shape" Master="1"><Cell N="PinX" V="6"/><Cell N="PinY" V="2"/><Cell N="TxtPinY" V="0.4" U="IN"/></Shape>"#,
);

fn drawing() -> Vec<u8> {
    drawing_of(CARD, SHAPES)
}

/// The drawing with `card` as the shape of master 1 and `shapes` on its page.
fn drawing_of(card: &str, shapes: &str) -> Vec<u8> {
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Card").shapes(card))
        .master(MasterSpec::new(2, "Plain").shapes(PLAIN))
        .page(PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(shapes))
        .build()
}

fn read_doc(bytes: &[u8]) -> Document {
    read(bytes, &diacraft_vsdx::Limits::default()).unwrap().0
}

fn part(bytes: &[u8], name: &str) -> Vec<u8> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    package.part(name).unwrap().to_vec()
}

/// The shape `id` among `shapes`, at any depth.
fn shape_in<'d>(shapes: impl Iterator<Item = &'d Arc<Shape>>, id: u32) -> Shape {
    let mut stack: Vec<Arc<Shape>> = shapes.cloned().collect();
    while let Some(shape) = stack.pop() {
        if shape.id == id {
            return Shape::clone(&shape);
        }
        stack.extend(shape.children.iter().cloned());
    }
    panic!("no shape {id}")
}

/// What a cell says: its formula (`Inh` for an inherited one, nothing for none), its value and its unit.
fn said(cell: &Cell) -> String {
    let formula = match &cell.formula {
        FormulaSlot::Local(formula) => format!("={}", formula.source),
        FormulaSlot::Inherit => "=Inh".to_owned(),
        FormulaSlot::Absent => String::new(),
        FormulaSlot::NoFormula => "=No Formula".to_owned(),
    };
    format!(
        "{}{formula}{}",
        cell.value.as_ref().map_or("", |value| value.text()),
        cell.unit.as_deref().map_or(String::new(), |unit| format!(" {unit}"))
    )
}

/// The cells of the text block that `shape` holds itself.
fn block(shape: &Shape) -> BTreeMap<&'static str, String> {
    BLOCK.into_iter().filter_map(|name| Some((name, said(shape.sheet.cells.get(name)?)))).collect()
}

fn on_page(doc: &Document, id: u32) -> BTreeMap<&'static str, String> {
    block(&shape_in(doc.pages.get(0).unwrap().shapes.iter(), id))
}

fn in_card(doc: &Document, id: u32) -> BTreeMap<&'static str, String> {
    block(&shape_in(doc.master(1).unwrap().shapes.iter(), id))
}

fn cells(expected: &[(&'static str, &str)]) -> BTreeMap<&'static str, String> {
    expected.iter().map(|(name, said)| (*name, (*said).to_owned())).collect()
}

/// `doc` with `cell` written on the top-level shape `id` of its page.
fn with_cell(mut doc: Document, id: u32, name: &str, cell: Cell) -> Document {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell);
    doc
}

fn from_the_model(doc: &Document) -> Written {
    write_with(doc, None, &WriteOptions::default()).unwrap()
}

/// Saves `doc` into the file `original` that reads as `base`.
fn save_into(doc: &Document, original: &[u8], base: &Document) -> Written {
    write_with(doc, Some(&OriginalBytes { bytes: original, baseline: Some(base) }), &WriteOptions::default()).unwrap()
}

/// The title of the card with its block whole: what it held, and each missing cell with its own formula and the value that gives.
fn whole_title() -> BTreeMap<&'static str, String> {
    cells(&[
        ("TxtWidth", "2=Width*1 IN"),
        ("TxtHeight", "0.2=Height*0.4 IN"),
        ("TxtPinX", "1=Width*0.5 IN"),
        ("TxtPinY", "0.5=Height*1 IN"),
        ("TxtLocPinX", "1=TxtWidth*0.5 IN"),
        ("TxtLocPinY", "0.2=TxtHeight*1 IN"),
        ("TxtAngle", "0 DEG"),
    ])
}

/// The box of 1.5 by 1 whose text pin was moved, with its block whole.
fn whole_box() -> BTreeMap<&'static str, String> {
    cells(&[
        ("TxtWidth", "1.5=Width*1 IN"),
        ("TxtHeight", "1=Height*1 IN"),
        ("TxtPinX", "0.75=Width*0.5 IN"),
        ("TxtPinY", "-0.2=Height*-0.2 IN"),
        ("TxtLocPinX", "0.75=TxtWidth*0.5 IN"),
        ("TxtLocPinY", "0.5=TxtHeight*0.5 IN"),
        ("TxtAngle", "0 DEG"),
    ])
}

/// Writes the drawing of `card` and `shapes` from the model and reads it back, with no warning.
fn written_from_the_model(card: &str, shapes: &str) -> Document {
    let written = from_the_model(&read_doc(&drawing_of(card, shapes)));
    assert!(written.warnings.is_empty(), "{:?}", written.warnings);
    read_doc(&written.bytes)
}

/// The block of a shape of 2 by 1 that states what `own` says, with each other cell as the writer gives it.
fn whole_of(own: &[(&'static str, &str)]) -> BTreeMap<&'static str, String> {
    let mut all = cells(&[
        ("TxtWidth", "2=Width*1 IN"),
        ("TxtHeight", "1=Height*1 IN"),
        ("TxtPinX", "1=Width*0.5 IN"),
        ("TxtPinY", "0.5=Height*0.5 IN"),
        ("TxtLocPinX", "1=TxtWidth*0.5 IN"),
        ("TxtLocPinY", "0.5=TxtHeight*0.5 IN"),
        ("TxtAngle", "0 DEG"),
    ]);
    all.extend(cells(own));
    all
}

#[test]
fn a_master_shape_that_holds_a_part_of_its_text_block_is_written_with_the_whole() {
    let doc = read_doc(&from_the_model(&read_doc(&drawing())).bytes);
    assert_eq!(in_card(&doc, 6), whole_title());
    assert_eq!(in_card(&doc, 7), cells(&[]), "a shape that holds no cell of a block reads the formulas everywhere");
    let mut whole = in_card(&read_doc(&drawing()), 8);
    assert_eq!(whole.insert("TxtAngle", "0 DEG".to_owned()), None);
    assert_eq!(in_card(&doc, 8), whole, "the angle alone was missing");
}

#[test]
fn an_instance_of_another_size_holds_the_values_of_its_own() {
    let doc = read_doc(&from_the_model(&read_doc(&drawing())).bytes);
    assert_eq!(on_page(&doc, 2), cells(&[]), "the size of the master: the master's values hold");
    assert_eq!(on_page(&doc, 12), cells(&[("TxtWidth", "3=Inh IN"), ("TxtPinX", "1.5=Inh IN"), ("TxtLocPinX", "1.5=Inh IN")]));
    for id in [3, 4, 13, 14, 21, 24] {
        assert_eq!(on_page(&doc, id), cells(&[]), "shape {id}");
    }
}

#[test]
fn a_shape_that_holds_a_part_of_its_text_block_itself_is_written_with_the_whole() {
    let doc = read_doc(&from_the_model(&read_doc(&drawing())).bytes);
    assert_eq!(on_page(&doc, 22), whole_box());
    let turned = cells(&[
        ("TxtWidth", "0.3=Width*1 CM"),
        ("TxtHeight", "0.7=Height*1"),
        ("TxtPinX", "0.15=Width*0.5 CM"),
        ("TxtPinY", "0.35=Height*0.5"),
        ("TxtLocPinX", "0.15=TxtWidth*0.5 CM"),
        ("TxtLocPinY", "0.35=TxtHeight*0.5"),
        ("TxtAngle", "1.5 DEG"),
    ]);
    assert_eq!(on_page(&doc, 23), turned);
}

#[test]
fn a_size_that_is_no_number_gives_no_cell() {
    let doc = read_doc(&from_the_model(&read_doc(&drawing())).bytes);
    let expected = cells(&[("TxtHeight", "0.5 IN"), ("TxtPinY", "0.5=Height*0.5"), ("TxtLocPinY", "0.25=TxtHeight*0.5 IN"), ("TxtAngle", "0 DEG")]);
    assert_eq!(on_page(&doc, 25), expected, "the cells along the height, and none along the width");
}

#[test]
fn a_block_the_file_holds_in_part_stays_as_it_is_when_another_shape_changes() {
    let original = drawing();
    let base = read_doc(&original);
    let written = save_into(&with_cell(base.clone(), 24, "PinX", Cell::number(6.5)), &original, &base);
    let doc = read_doc(&written.bytes);
    assert_eq!(part(&written.bytes, MASTER_XML), part(&original, MASTER_XML));
    for id in [2, 12, 22, 23, 24, 25] {
        assert_eq!(on_page(&doc, id), on_page(&base, id), "shape {id}");
    }
    assert!(written.as_written.is_none(), "the drawing was written as it was given");
}

#[test]
fn an_edit_that_gives_a_shape_a_part_of_a_block_writes_the_whole_and_no_other_shape() {
    let original = drawing();
    let base = read_doc(&original);
    let moved = Cell::with_formula("Height*1.2", Some(diacraft_doc::Value::from_text("1.2"))).with_unit("IN");
    let written = save_into(&with_cell(base.clone(), 21, "TxtPinY", moved), &original, &base);
    let doc = read_doc(&written.bytes);
    let expected = cells(&[
        ("TxtWidth", "2=Width*1 IN"),
        ("TxtHeight", "1=Height*1 IN"),
        ("TxtPinX", "1=Width*0.5 IN"),
        ("TxtPinY", "1.2=Height*1.2 IN"),
        ("TxtLocPinX", "1=TxtWidth*0.5 IN"),
        ("TxtLocPinY", "0.5=TxtHeight*0.5 IN"),
        ("TxtAngle", "0 DEG"),
    ]);
    assert_eq!(on_page(&doc, 21), expected);
    assert_eq!(on_page(&doc, 22), on_page(&base, 22), "another shape keeps what the file holds");
    let as_written = written.as_written.expect("the drawing with the block whole is handed back");
    assert_eq!(on_page(&as_written, 21), expected);
}

#[test]
fn a_new_instance_of_a_master_the_file_holds_in_part_has_the_whole_block_itself() {
    let original = drawing();
    let base = read_doc(&original);
    let mut doc = base.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut copy = shape_in(page.shapes.iter(), 1);
    copy.id = 31;
    for (at, id) in [(0, 32), (1, 33), (2, 34)] {
        Arc::make_mut(copy.children.get_mut(at).unwrap()).id = id;
    }
    page.shapes.push(Arc::new(copy));
    let written = read_doc(&save_into(&doc, &original, &base).bytes);
    assert_eq!(in_card(&written, 6), in_card(&base, 6), "the master is the file's");
    let missing = cells(&[("TxtWidth", "2=Width*1 IN"), ("TxtPinX", "1=Width*0.5 IN"), ("TxtLocPinX", "1=TxtWidth*0.5 IN"), ("TxtAngle", "0 DEG")]);
    assert_eq!(on_page(&written, 32), missing);
    assert_eq!((on_page(&written, 33), on_page(&written, 34)), (cells(&[]), cells(&[("TxtAngle", "0 DEG")])));
    assert_eq!(on_page(&written, 2), cells(&[]), "the instance the file held keeps what it holds");
}

#[test]
fn a_second_save_of_the_file_read_back_writes_the_same_parts() {
    let drawn = read_doc(&drawing());
    let first = from_the_model(&drawn).bytes;
    let again = read_doc(&first);
    let same = |bytes: &[u8]| assert_eq!((part(bytes, PAGE_XML), part(bytes, MASTER_XML)), (part(&first, PAGE_XML), part(&first, MASTER_XML)));
    same(&save_into(&again, &first, &again).bytes);
    // The drawing as it was before the first save, which holds none of the cells the file has, gives the same parts too.
    same(&save_into(&drawn, &first, &again).bytes);
}

#[test]
fn a_save_with_no_edit_writes_no_cell() {
    let original = drawing();
    let doc = read_doc(&original);
    let written = save_into(&doc, &original, &doc);
    assert_eq!(part(&written.bytes, PAGE_XML), part(&original, PAGE_XML));
    assert_eq!(part(&written.bytes, MASTER_XML), part(&original, MASTER_XML));
}

#[test]
fn a_shape_that_states_one_part_of_its_text_block_is_written_with_the_rest_of_it() {
    let doc = written_from_the_model(CARD, LONE);
    assert_eq!(on_page(&doc, 31), whole_of(&[("TxtWidth", "1.2 IN"), ("TxtLocPinX", "0.6=TxtWidth*0.5 IN")]), "only the width");
    assert_eq!(on_page(&doc, 32), whole_of(&[("TxtLocPinX", "0.3 IN"), ("TxtLocPinY", "0.1 IN")]), "only the pin inside the block");
    assert_eq!(on_page(&doc, 33), whole_of(&[("TxtAngle", "0.5 DEG")]), "only the angle");
    let angle_only_missing = [
        ("TxtWidth", "1.6 IN"),
        ("TxtHeight", "0.4 IN"),
        ("TxtPinX", "1 IN"),
        ("TxtPinY", "0.5 IN"),
        ("TxtLocPinX", "0.8 IN"),
        ("TxtLocPinY", "0.2 IN"),
    ];
    assert_eq!(on_page(&doc, 34), whole_of(&angle_only_missing), "only the angle is missing: the file says 0");
}

#[test]
fn a_shape_whose_master_says_nothing_of_the_block_is_written_with_the_whole_of_its_own() {
    let doc = written_from_the_model(CARD, OWN_HEIGHT);
    assert_eq!(on_page(&doc, 41), whole_of(&[("TxtHeight", "0.25 IN"), ("TxtLocPinY", "0.125=TxtHeight*0.5 IN")]));
    assert_eq!(block(&shape_in(doc.master(2).unwrap().shapes.iter(), 5)), cells(&[]), "the master still says nothing");
}

#[test]
fn a_master_that_states_a_part_of_the_block_is_written_whole_where_its_shape_says_nothing() {
    let doc = written_from_the_model(PART_CARD, SILENT);
    assert_eq!(in_card(&doc, 5), whole_of(&[("TxtPinY", "0.2 IN"), ("TxtHeight", "0.3 IN"), ("TxtLocPinY", "0.15=TxtHeight*0.5 IN")]));
    assert_eq!(on_page(&doc, 51), cells(&[]), "an instance of the master's size holds no cell of its own");
}

#[test]
fn a_block_a_master_states_whole_counts_as_stated_and_is_not_rewritten() {
    let original = read_doc(&drawing_of(WHOLE_CARD, WHOLE_SHAPES));
    let doc = written_from_the_model(WHOLE_CARD, WHOLE_SHAPES);
    assert_eq!(in_card(&doc, 5), in_card(&original, 5));
    for id in [61, 62] {
        assert_eq!(on_page(&doc, id), on_page(&original, id), "shape {id}");
    }
}
