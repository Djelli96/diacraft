use std::sync::Arc;

use diacraft_doc::{Cell, Document, Master, Page, Shape, ShapeList, Style, Value};

use super::*;

pub(super) fn master(id: u32, name: &str) -> Master {
    Master { id, name: Some(Arc::from(name)), name_u: Some(Arc::from(name)), ..Master::default() }
}

pub(super) fn instance(id: u32, of: u32) -> Shape {
    let mut shape = Shape::new(id);
    shape.master = Some(of);
    shape
}

/// A shape whose cell `cell` is `USE("name")`.
pub(super) fn naming(id: u32, cell: &str, name: &str) -> Shape {
    let mut shape = Shape::new(id);
    Arc::make_mut(&mut shape.sheet).cells.insert(cell.into(), Cell::with_formula(&format!("USE(\"{name}\")"), Value::from_number(254.0)));
    shape
}

pub(super) fn drawing(masters: Vec<Master>, shapes: Vec<Shape>) -> Document {
    let mut doc = Document::empty();
    for m in masters {
        doc.add_master(m).unwrap();
    }
    let mut page = Page::new(1, "Page-1");
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc.pages.push(Arc::new(page));
    doc
}

#[test]
fn no_stencil_of_the_catalogue_takes_the_document_stencils_id() {
    assert!(crate::stencil::find_stencil(ID).is_none());
    assert!(crate::stencil::bundled_rows::find(ID).is_none());
    assert!(crate::stencil::stencils().iter().all(|s| s.id != ID));
    assert!(crate::stencil::bundled_rows::rows().iter().all(|row| row.id != ID));
    // A stencil file is `file-n`, which is never this id.
    assert_ne!(crate::stencil::OpenedStencils::new().next_id(), ID);
}

#[test]
fn the_walk_counts_instances_at_every_depth_once_for_each_shape() {
    let mut group = Shape::new(10);
    group.children = ShapeList::from_vec(vec![Arc::new(instance(11, 1)), Arc::new(instance(12, 2))]);
    let doc = drawing(vec![master(1, "Box"), master(2, "Star")], vec![instance(1, 1), instance(2, 1), group]);
    let uses = Uses::scan(&doc);
    assert_eq!(uses.of(1), Some(Use { shapes: 3, styles: 0, ..Use::default() }));
    assert_eq!(uses.of(2), Some(Use { shapes: 1, styles: 0, ..Use::default() }));
    assert_eq!(uses.of(3), None);
    assert!(!uses.is_cut());
}

#[test]
fn a_shape_that_names_a_master_in_two_cells_uses_it_once() {
    let mut shape = naming(1, "LinePattern", "Dash");
    Arc::make_mut(&mut shape.sheet).cells.insert("EndArrow".into(), Cell::with_formula("USE(\"Dash\")", Value::from_number(254.0)));
    let doc = drawing(vec![master(1, "Dash")], vec![shape]);
    assert_eq!(Uses::scan(&doc).of(1), Some(Use { shapes: 1, styles: 0, by_universal_name: true, ..Use::default() }));
}

#[test]
fn a_cell_names_a_master_by_its_unique_id_and_a_plain_formula_names_none() {
    let mut dash = master(1, "Dash");
    dash.unique_id = Some(Arc::from("{AAAAAAAA-0000-0000-0000-000000000001}"));
    let mut plain = Shape::new(2);
    Arc::make_mut(&mut plain.sheet).cells.insert("FillPattern".into(), Cell::with_formula("Width*2", Value::from_number(1.0)));
    let doc = drawing(vec![dash, master(2, "Other")], vec![naming(1, "FillPattern", "Dash"), plain, naming(3, "EndArrow", "Missing")]);
    let uses = Uses::scan(&doc);
    assert_eq!(uses.of(1), Some(Use { shapes: 1, styles: 0, by_universal_name: true, ..Use::default() }));
    assert_eq!(uses.of(2), None);
}

#[test]
fn a_style_and_a_shape_of_a_master_are_users_too() {
    let mut doc = drawing(vec![master(1, "Dash"), master(2, "Box")], vec![]);
    let mut style = Style { id: 3, ..Style::default() };
    Arc::make_mut(&mut style.sheet).cells.insert("LinePattern".into(), Cell::with_formula("USE(\"Dash\")", Value::from_number(254.0)));
    doc.add_style(style).unwrap();
    Arc::make_mut(doc.masters.get_mut(1).unwrap()).shapes = ShapeList::from_vec(vec![Arc::new(naming(5, "EndArrow", "Dash"))]);
    assert_eq!(Uses::scan(&doc).of(1), Some(Use { shapes: 1, styles: 1, by_universal_name: true, ..Use::default() }));
}

#[test]
fn the_listing_leaves_out_hidden_masters_and_keeps_the_drawings_order() {
    let hidden = |id: u32, name: &str| {
        let mut m = master(id, name);
        m.raw = diacraft_doc::RawAttrs::from_pairs([("Hidden", "1")]);
        m
    };
    let doc = drawing(vec![master(1, "Box"), hidden(2, "Ring"), master(3, "Star")], vec![]);
    let listed = listing(&doc);
    let names: Vec<&str> = listed["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Box", "Star"]);
    assert_eq!(listed["masters_total"], 2);
    assert_eq!(listed["id"], ID);
    assert_eq!(listed["document"], true);
}

/// A line that comes with DiaCraft, dropped again from the drawing that holds its master, stands where it is dropped, as its first drop does. Catches a line whose pin, length and turn are
/// its master's own (`Width*0.5` and the like) and do not follow the instance's ends: it is drawn at the corner of the page and moves with neither its ends nor a drag.
#[test]
fn a_built_in_line_dropped_from_the_document_stencil_stands_between_its_ends_as_its_first_drop_does() {
    let (mut lines, mut wrong) = (0, Vec::new());
    for spec in ["arrows", "pipes-1", "valves-2", "cause-effect"]
        .iter()
        .flat_map(|id| crate::stencil::named_stencil(id).unwrap().listed())
        .filter(|m| !m.is_hidden())
    {
        let mut doc = Document::new_blank();
        let page = doc.pages.get(0).unwrap().id;
        let first = crate::draw::drop_shape(&mut doc, page, spec, 2.0, 8.0).unwrap();
        let is_line = {
            let reader = crate::draw::Reader::new(&doc);
            let sheet = diacraft_doc::SheetRef::Shape(reader.find(page, first.id).unwrap());
            reader.is_one_d(&sheet)
        };
        if !is_line {
            continue;
        }
        lines += 1;
        let again = crate::stencil::drop_own(&mut doc, page, first.master, (5.0, 5.0), first.id, crate::draw::Follow::Page).unwrap();
        let pin = |id: u32| crate::draw::shape_frame(&doc, page, id).map(|frame| (frame.pin_x, frame.pin_y)).unwrap();
        let (a, b) = (pin(first.id), pin(again.info.id));
        if ((b.0 - 5.0) - (a.0 - 2.0)).hypot((b.1 - 5.0) - (a.1 - 8.0)) > 1e-6 {
            wrong.push(format!("{}: its pin is at {b:?} for a drop at (5, 5)", spec.id));
        }
    }
    assert!(lines > 40, "{lines} lines were dropped");
    assert!(wrong.is_empty(), "{} of {lines} lines are out of place:\n{}", wrong.len(), wrong.join("\n"));
}

/// The master a line's drop copies into the drawing holds the pin as a formula of the ends, so that whatever takes an instance of that master finds it standing between them. Catches a master
/// that keeps its own `Width*0.5`.
#[test]
fn the_master_a_built_in_line_brings_holds_its_pin_as_a_formula_of_its_ends() {
    let (mut lines, mut wrong) = (0, Vec::new());
    for spec in ["arrows", "pipes-1", "valves-2", "cause-effect"]
        .iter()
        .flat_map(|id| crate::stencil::named_stencil(id).unwrap().listed())
        .filter(|m| !m.is_hidden())
    {
        let mut doc = Document::new_blank();
        let page = doc.pages.get(0).unwrap().id;
        let first = crate::draw::drop_shape(&mut doc, page, spec, 2.0, 8.0).unwrap();
        let is_line = {
            let reader = crate::draw::Reader::new(&doc);
            let sheet = diacraft_doc::SheetRef::Shape(reader.find(page, first.id).unwrap());
            reader.is_one_d(&sheet)
        };
        if !is_line {
            continue;
        }
        lines += 1;
        let shape = doc.master(first.master).and_then(|m| m.shapes.get(0)).unwrap();
        for (pin, ends) in [("PinX", ["BeginX", "EndX"]), ("PinY", ["BeginY", "EndY"])] {
            let formula = shape.sheet.cell(pin).and_then(|cell| cell.formula.text()).unwrap_or_default();
            if !ends.iter().any(|end| formula.contains(end)) {
                wrong.push(format!("{}: {pin} is {formula:?}", spec.id));
            }
        }
    }
    assert!(lines > 40, "{lines} lines were dropped");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every line that comes with DiaCraft, dropped again from the drawing that holds its master, stands where and as its first drop does: the same pin from the drop point, the same length and turn, and,
/// for a figure with a thickness of its own, the same height.
#[test]
fn every_line_that_comes_with_diacraft_drops_from_the_document_stencil_as_its_first_drop_does() {
    let (mut lines, mut wrong) = (0, Vec::new());
    for spec in crate::stencil::stencils().iter().flat_map(|stencil| stencil.listed()).filter(|master| !master.is_hidden()) {
        let mut doc = Document::new_blank();
        let page = doc.pages.get(0).unwrap().id;
        let Ok(first) = crate::draw::drop_shape(&mut doc, page, spec, 2.0, 8.0) else { continue };
        let is_line = {
            let reader = crate::draw::Reader::new(&doc);
            let sheet = diacraft_doc::SheetRef::Shape(reader.find(page, first.id).unwrap());
            reader.is_one_d(&sheet)
        };
        if !is_line {
            continue;
        }
        lines += 1;
        let again = crate::stencil::drop_own(&mut doc, page, first.master, (5.0, 5.0), first.id, crate::draw::Follow::Page).unwrap();
        let frame = |id: u32| crate::draw::shape_frame(&doc, page, id).unwrap();
        let (a, b) = (frame(first.id), frame(again.info.id));
        let moved = ((b.pin_x - 5.0) - (a.pin_x - 2.0)).hypot((b.pin_y - 5.0) - (a.pin_y - 8.0));
        let turned = (b.angle - a.angle).abs();
        let thick = if spec.is_fixed_1d() { (b.height - a.height).abs() } else { 0.0 };
        // A master writes its ends to fewer places than the master's length holds (1.5748 in for 40 mm), so the two lengths differ by that rounding and by no more.
        let longer = (b.width - a.width).abs();
        if [moved, turned, thick].iter().any(|off| *off > 1e-6) || longer > 1e-4 {
            wrong.push(format!("{}: {b:?} for a drop at (5, 5), and {a:?} for the first at (2, 8)", spec.id));
        }
    }
    assert!(lines > 600, "{lines} lines were dropped");
    assert!(wrong.is_empty(), "{} of {lines} lines are out of place:\n{}", wrong.len(), wrong.join("\n"));
}

/// A call reads an instance with no name of its own as a reference to a cell does, so a rename of its master must leave the `NameU` it is read by.
#[test]
fn a_call_that_reads_an_instance_by_its_master_keeps_the_stem_of_that_master() {
    let mut reader = Shape::new(2);
    let call = Cell::with_formula("LEN(Door.1!SHAPETEXT(TheText))", Value::from_number(3.0));
    Arc::make_mut(&mut reader.sheet).cells.insert("Width".into(), call);
    let doc = drawing(vec![master(1, "Door"), master(2, "Gate")], vec![instance(1, 1), reader]);
    let uses = Uses::scan(&doc);
    assert_eq!([1, 2].map(|id| doc.master(id).map(|m| uses.is_read_by_stem(m))), [Some(true), Some(false)]);
}
