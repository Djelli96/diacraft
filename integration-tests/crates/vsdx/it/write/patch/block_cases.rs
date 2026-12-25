//! Every way in which a shape and its master can state the seven cells of a text block. The program that opens the file counts a cell that is missing beside others as 0, and gives a shape with none
//! of the seven the block of its own box ([`counted`]). That rule is held to fifteen boxes of which it is known where their words stand there, and then to a file of every case, in which each block
//! is to be the one that is drawn here.

use std::array::from_fn;

use diacraft_doc::{Document, Shape};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder};
use diacraft_vsdx::{Limits, WriteOptions, read, write_with};

/// The seven cells of a text block, the angle last.
const CELLS: [&str; 7] = ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtAngle"];

/// What a shape states for each of the cells, and what a master does. No number here is what the formula of its cell gives.
const OF_A_SHAPE: [f64; 7] = [1.1, 0.4, 0.9, 0.2, 0.45, 0.27, 1.4];
const OF_A_MASTER: [f64; 7] = [0.8, 0.3, 0.6, 0.7, 0.35, 0.1, 0.6];

/// The number of ways in which each of the seven cells is stated by nobody, by the shape or by the master.
const CASES: usize = 3 * 3 * 3 * 3 * 3 * 3 * 3;

/// What a shape states itself, and what its master does, if it has one.
struct Case {
    own: Stated,
    master: Option<Stated>,
}

/// Where the words of a box stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Words {
    InTheBox,
    OverTheLeftBorder,
    OverTheRightBorder,
    OverTheLowerBorder,
    OverTheUpperBorder,
    OneLetterOnALine,
}

/// What is stated of the seven cells.
type Stated = [Option<f64>; 7];

/// The width and the height of a shape.
type Size = (f64, f64);

impl Case {
    /// What the shape and its master state together.
    fn both(&self) -> Stated {
        from_fn(|at| self.own[at].or(self.master.and_then(|master| master[at])))
    }
}

/// The block that is drawn here: a cell that is not stated is a share of the size of the shape or of the block.
fn drawn(stated: Stated, (across, up): Size) -> [f64; 7] {
    let [width, height, pin_x, pin_y, loc_x, loc_y, angle] = stated;
    let (width, height) = (width.unwrap_or(across), height.unwrap_or(up));
    let pins = [pin_x.unwrap_or(across * 0.5), pin_y.unwrap_or(up * 0.5), loc_x.unwrap_or(width * 0.5), loc_y.unwrap_or(height * 0.5)];
    let [pin_x, pin_y, loc_x, loc_y] = pins;
    [width, height, pin_x, pin_y, loc_x, loc_y, angle.unwrap_or(0.0)]
}

/// The block that the program counts with: a cell that is not stated is 0, but where none is.
fn counted(stated: Stated, size: Size) -> [f64; 7] {
    if stated.iter().all(Option::is_none) { drawn(stated, size) } else { stated.map(|cell| cell.unwrap_or(0.0)) }
}

/// Where words in the middle of `block` stand in a box of `size`.
fn words(block: [f64; 7], (across, up): Size) -> Words {
    let [width, height, pin_x, pin_y, loc_x, loc_y, _] = block;
    let (x, y) = (pin_x - loc_x + width * 0.5, pin_y - loc_y + height * 0.5);
    if near(width, 0.0) {
        Words::OneLetterOnALine
    } else if near(x, 0.0) {
        Words::OverTheLeftBorder
    } else if near(x, across) {
        Words::OverTheRightBorder
    } else if near(y, 0.0) {
        Words::OverTheLowerBorder
    } else if near(y, up) {
        Words::OverTheUpperBorder
    } else {
        Words::InTheBox
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// A box of `size`, with the cells it states.
fn shape_xml(id: usize, master: &str, size: Size, stated: Stated) -> String {
    let cells = CELLS.iter().zip(stated).filter_map(|(name, cell)| {
        let unit = if *name == "TxtAngle" { "DEG" } else { "IN" };
        Some(format!(r#"<Cell N="{name}" V="{}" U="{unit}"/>"#, cell?))
    });
    let place = r#"<Cell N="PinX" V="4" U="IN"/><Cell N="PinY" V="4" U="IN"/>"#;
    let sizes = format!(r#"<Cell N="Width" V="{}" U="IN"/><Cell N="Height" V="{}" U="IN"/>"#, size.0, size.1);
    let cells: String = cells.collect();
    format!(r#"<Shape ID="{id}" Type="Shape"{master}>{place}{sizes}{cells}<Text>Box</Text></Shape>"#)
}

/// A drawing whose shape `n` + 1 is the case `n`, of `size`, with a master of `of_masters` for each way in which one is stated.
fn drawing_of(cases: &[Case], size: Size, of_masters: Size) -> Document {
    let mut masters: Vec<Stated> = Vec::new();
    let mut shapes = String::new();
    for (at, case) in cases.iter().enumerate() {
        let link = case.master.map_or(String::new(), |stated| {
            if !masters.contains(&stated) {
                masters.push(stated);
            }
            let id = masters.iter().position(|master| *master == stated).unwrap() + 1;
            format!(r#" Master="{id}""#)
        });
        shapes.push_str(&shape_xml(at + 1, &link, size, case.own));
    }
    let page = PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&shapes);
    let mut file = VsdxBuilder::new().page(page);
    for (id, stated) in (1..).zip(masters) {
        file = file.master(MasterSpec::new(id, &format!("Box {id}")).shapes(&shape_xml(5, "", of_masters, stated)));
    }
    read(&file.build(), &Limits::default()).unwrap().0
}

/// The drawing that the file of `doc` reads as, written from the model.
fn written(doc: &Document) -> Document {
    read(&write_with(doc, None, &WriteOptions::default()).unwrap().bytes, &Limits::default()).unwrap().0
}

/// The blocks that the program counts with for the shapes of the page, in their order.
fn blocks(doc: &Document) -> Vec<[f64; 7]> {
    let block = |shape: &Shape| {
        let master = shape.master.map(|id| &**doc.master(id).unwrap().shapes.get(0).unwrap());
        let cell = |name: &str| [Some(shape), master].into_iter().flatten().find_map(|shape| shape.sheet.cells.get(name)?.value.as_ref()?.number());
        counted(CELLS.map(cell), (cell("Width").unwrap(), cell("Height").unwrap()))
    };
    doc.pages.get(0).unwrap().shapes.iter().map(|shape| block(shape)).collect()
}

/// The cases of the seven cells: those of a shape and its master, twice, the second time with a master that states what the shape does too, and those of a shape with no master.
fn every_case() -> Vec<Case> {
    let mut cases = Vec::new();
    for master_too in [false, true] {
        for code in 0..CASES {
            let mut rest = code;
            let by: [usize; 7] = from_fn(|_| {
                let digit = rest % 3;
                rest /= 3;
                digit
            });
            let own = from_fn(|at| (by[at] == 1).then_some(OF_A_SHAPE[at]));
            let master = from_fn(|at| (by[at] == 2 || (master_too && by[at] == 1)).then_some(OF_A_MASTER[at]));
            cases.push(Case { own, master: Some(master) });
            if !master_too && !by.contains(&2) {
                cases.push(Case { own, master: None });
            }
        }
    }
    cases
}

#[test]
fn a_cell_missing_beside_others_counts_as_nothing_in_the_file_given_and_none_is_missing_in_the_one_written() {
    let size = (1.8, 0.5);
    let all: Stated = drawn([None; 7], size).map(Some);
    let only = |names: &[&str]| -> Stated { from_fn(|at| all[at].filter(|_| names.contains(&CELLS[at]))) };
    let without = |name: &str| -> Stated { from_fn(|at| all[at].filter(|_| CELLS[at] != name)) };
    let of_the_height = only(&["TxtHeight", "TxtPinY", "TxtLocPinY"]);
    let boxes = [
        ("none", only(&[]), None, Words::InTheBox),
        ("all", all, None, Words::InTheBox),
        ("no TxtPinX", without("TxtPinX"), None, Words::OverTheLeftBorder),
        ("no TxtPinY", without("TxtPinY"), None, Words::OverTheLowerBorder),
        ("no TxtWidth", without("TxtWidth"), None, Words::OneLetterOnALine),
        ("no TxtHeight", without("TxtHeight"), None, Words::OverTheLowerBorder),
        ("no TxtLocPinX", without("TxtLocPinX"), None, Words::OverTheRightBorder),
        ("no TxtLocPinY", without("TxtLocPinY"), None, Words::OverTheUpperBorder),
        ("no TxtAngle", without("TxtAngle"), None, Words::InTheBox),
        ("only TxtHeight", only(&["TxtHeight"]), None, Words::OneLetterOnALine),
        ("only TxtPinY", only(&["TxtPinY"]), None, Words::OneLetterOnALine),
        ("only TxtAngle", only(&["TxtAngle"]), None, Words::OneLetterOnALine),
        ("only TxtHeight, of a master that states none", only(&["TxtHeight"]), Some(only(&[])), Words::OneLetterOnALine),
        ("none, of a master that states a part", only(&[]), Some(of_the_height), Words::OneLetterOnALine),
        ("none, of a master that states none", only(&[]), Some(only(&[])), Words::InTheBox),
    ];
    let cases = boxes.map(|(_, own, master, _)| Case { own, master });
    let given = drawing_of(&cases, size, size);
    let (before, after) = (blocks(&given), blocks(&written(&given)));
    assert_eq!((before.len(), after.len()), (boxes.len(), boxes.len()));
    for (((stated, _, _, expected), before), after) in boxes.into_iter().zip(before).zip(after) {
        assert_eq!(words(before, size), expected, "the file given, {stated}: {before:?}");
        assert_eq!(words(after, size), Words::InTheBox, "the file written, {stated}: {after:?}");
    }
}

#[test]
fn every_case_of_the_seven_cells_is_written_as_the_block_that_is_drawn_here() {
    let cases = every_case();
    assert_eq!(cases.len(), 2 * CASES + 128);
    let size = (3.0, 1.5);
    let found = blocks(&written(&drawing_of(&cases, size, (2.0, 1.0))));
    assert_eq!(found.len(), cases.len());
    let wrong: Vec<String> = cases
        .iter()
        .zip(found)
        .filter_map(|(case, found)| {
            let drawn = drawn(case.both(), size);
            let same = drawn.iter().zip(found).all(|(drawn, found)| near(*drawn, found));
            (!same).then(|| format!("own {:?}, master {:?}: {found:?} for {drawn:?}", case.own, case.master))
        })
        .collect();
    assert!(wrong.is_empty(), "{} of {} cases, such as\n{}", wrong.len(), cases.len(), wrong.iter().take(8).cloned().collect::<Vec<_>>().join("\n"));
}
