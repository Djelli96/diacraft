//! Words stand in a file where they stand here. A shape that states one of the seven cells of its text block is written to a VSDX file with all of them, whatever made it: a program that
//! reads a missing width as 0 puts one letter on a line. The Text tool, a data graphic and the readers of `.odg` and `.drawio` files each write blocks of their own.

use diacraft_doc::{Document, Owner, Resolver, ShapeList, ShapeRef};
use diacraft_engine::Session;
use diacraft_opc::{Limits, Package};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::drop_shape;
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, run};

/// The lengths of a text block.
const LENGTHS: [&str; 6] = ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY"];

const ANGLE: &str = "TxtAngle";

fn save_as(s: &mut Session, dir: &Dir, file: &str) -> Value {
    run(s, "file.save_as", json!({ "path": dir.path(file) }))
}

/// The shapes of the file that hold a part of a text block, themselves and by their masters, and how many hold one whole.
fn parts_of_blocks(file: &Document) -> (Vec<String>, usize) {
    fn walk(resolver: &Resolver<'_>, shapes: &ShapeList, owner: Owner, above: &[u32], found: &mut (Vec<String>, usize)) {
        for (place, shape) in shapes.iter().enumerate() {
            let mut path = above.to_vec();
            path.push(u32::try_from(place).unwrap());
            let at = ShapeRef { owner, path };
            let master = resolver.master_step(&at).ok().flatten().and_then(|step| resolver.shape(&step.shape));
            let holds = |name: &str| [Some(shape), master].into_iter().flatten().any(|shape| shape.sheet.cells.contains_key(name));
            let missing: Vec<&str> = LENGTHS.into_iter().chain([ANGLE]).filter(|name| !holds(name)).collect();
            match missing.len() {
                0 => found.1 += 1,
                7 => {}
                _ => found.0.push(format!("{owner:?} shape {}: no {missing:?}", shape.id)),
            }
            walk(resolver, &shape.children, owner, &at.path, found);
        }
    }
    let resolver = Resolver::new(file);
    let mut found = (Vec::new(), 0);
    for master in file.masters.iter() {
        walk(&resolver, &master.shapes, Owner::Master(master.id), &[], &mut found);
    }
    for page in file.pages.iter() {
        walk(&resolver, &page.shapes, Owner::Page(page.id), &[], &mut found);
    }
    found
}

/// Saves the drawing as VSDX: every block of the file is whole, and there are some.
fn assert_whole_blocks(s: &mut Session, what: &str) {
    let dir = Dir::new();
    save_as(s, &dir, "blocks.vsdx");
    let (parts, whole) = parts_of_blocks(&file_of(&dir, "blocks.vsdx"));
    assert_eq!(parts, Vec::<String>::new(), "{what}");
    assert!(whole > 0, "{what}: the drawing has a text block");
}

fn file_of(dir: &Dir, name: &str) -> Document {
    diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).unwrap().0
}

/// A plain box of no master, which says nothing of its text block.
fn plain_box(s: &mut Session, id: u32) {
    s.edit("add a box", |d| {
        let shape = ShapeBuilder::new(id).cell("PinX", "3").cell("PinY", "3").cell("Width", "2").cell("Height", "1").text("Box");
        *d = DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "11").cell("PageHeight", "8.5").shape(shape)).build();
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_cell_of_a_block_that_a_person_types_and_the_text_tool_write_a_whole_block() {
    for cell in LENGTHS.into_iter().chain([ANGLE]) {
        let mut s = blank_session();
        plain_box(&mut s, 1);
        run(&mut s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": cell, "formula": "0.4"}));
        assert_whole_blocks(&mut s, cell);
    }
    let steps = [
        ("text.block_move", json!({"id": 1, "dx": 0, "dy": 0.5})),
        ("text.block_rotate", json!({"id": 1, "by": 30})),
        ("text.block_resize", json!({"id": 1, "x": 2, "y": 3, "width": 2, "height": 1})),
    ];
    for (command, params) in steps {
        let mut s = blank_session();
        plain_box(&mut s, 1);
        run(&mut s, command, params);
        assert_whole_blocks(&mut s, command);
    }
}

#[test]
fn a_data_graphic_is_written_with_whole_blocks() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "orgchart.manager", 4.0, 5.0);
    run(&mut s, "data_graphic.apply", json!({"design": "sail-tag", "ids": [id], "field": "Name"}));
    assert_whole_blocks(&mut s, "a data graphic");
}

#[test]
fn a_drawing_of_another_format_is_written_with_whole_blocks() {
    let cell = |id: &str, style: &str, x: u32| {
        format!(
            r#"<mxCell id="{id}" value="A label" style="{style}" vertex="1" parent="1"><mxGeometry x="{x}" y="80" width="80" height="60" as="geometry"/></mxCell>"#
        )
    };
    let cells = [
        cell("a", "rounded=0;html=1;", 40),
        cell("b", "rounded=0;html=1;verticalLabelPosition=bottom;verticalAlign=top;", 200),
        cell("c", "rounded=0;html=1;labelPosition=right;align=left;", 360),
        cell("d", "rounded=0;html=1;horizontal=0;", 520),
        cell("e", "swimlane;html=1;", 680),
        r#"<mxCell id="f" value="Yes" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" parent="1" source="a" target="b"><mxGeometry x="0.2" y="8" relative="1" as="geometry"/></mxCell>"#.to_owned(),
    ]
    .concat();
    let dir = Dir::new();
    let drawio = format!(
        r#"<mxfile><diagram id="p" name="Page-1"><mxGraphModel pageWidth="1100" pageHeight="850"><root><mxCell id="0"/><mxCell id="1" parent="0"/>{cells}</root></mxGraphModel></diagram></mxfile>"#
    );
    let labels = dir.write("labels.drawio", drawio.as_bytes());
    let mut s = blank_session();
    let id = drop_shape(&mut s, "orgchart.manager", 4.0, 5.0);
    run(&mut s, "text.block_move", json!({"id": id, "dx": 0, "dy": 0.5}));
    save_as(&mut s, &dir, "card.odg");
    for path in [labels, dir.path("card.odg")] {
        assert_whole_blocks(&mut opened(&path), &path);
    }
}

/// A drawing as another program wrote it: a shape of no master that says only how high its text block is, and a box beside it.
fn a_file_with_half_a_block() -> Vec<u8> {
    let shapes = concat!(
        r#"<Shape ID="1" Type="Shape"><Cell N="PinX" V="2"/><Cell N="PinY" V="2"/><Cell N="Width" V="2" U="IN"/><Cell N="Height" V="1" U="IN"/><Cell N="TxtHeight" V="0.25" U="IN"/><Text>Words</Text></Shape>"#,
        r#"<Shape ID="2" Type="Shape"><Cell N="PinX" V="6"/><Cell N="PinY" V="2"/><Cell N="Width" V="1" U="IN"/><Cell N="Height" V="1" U="IN"/></Shape>"#,
    );
    let sheet = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#;
    VsdxBuilder::new().page(PageSpec::new(1, "P").sheet(sheet).shapes(shapes)).build()
}

/// The part of the file that holds the shapes of its page.
fn page_part(bytes: &[u8]) -> Vec<u8> {
    Package::read(bytes, &Limits::default()).unwrap().part(concat!("/vis", "io/pages/page1.xml")).unwrap().to_vec()
}

#[test]
fn a_file_saved_with_no_change_keeps_the_part_of_a_block_it_holds_and_warns_of_nothing() {
    let dir = Dir::new();
    let path = dir.write("half.vsdx", &a_file_with_half_a_block());
    let mut s = opened(&path);
    let saved = save_as(&mut s, &dir, "same.vsdx");
    assert_eq!(saved["warnings"], json!([]), "{saved}");
    assert_eq!(saved["checked"], json!({ "done": true, "classes": [], "as_values": false, "reason": null }), "{saved}");
    assert_eq!(page_part(&dir.read("same.vsdx")), page_part(&dir.read("half.vsdx")), "the page is as the file held it");
}

/// Saves a plain box twice, the second time after other words. A `typed` box holds a height of its text block that a person typed. → what each save answered.
fn saved_twice(dir: &Dir, name: &str, typed: bool) -> [Value; 2] {
    let mut s = blank_session();
    plain_box(&mut s, 1);
    if typed {
        run(&mut s, "sheet.set_cell", json!({"id": 1, "page": 1, "cell": "TxtHeight", "formula": "0.4"}));
    }
    let first = save_as(&mut s, dir, name);
    run(&mut s, "shape.set_text", json!({"id": 1, "page": 1, "text": "New words"}));
    [first, run(&mut s, "file.save", json!({}))]
}

#[test]
fn a_block_typed_on_a_plain_box_is_saved_whole_with_no_warning_and_again_after_an_edit() {
    let dir = Dir::new();
    let plain = saved_twice(&dir, "plain.vsdx", false);
    let typed = saved_twice(&dir, "typed.vsdx", true);
    for (saved, of_the_plain_box) in typed.iter().zip(&plain) {
        assert_eq!(saved["warnings"], json!([]), "{saved}");
        assert_eq!((&saved["checked"]["done"], &saved["checked"]["classes"]), (&json!(true), &json!([])), "{saved}");
        assert_eq!(saved["checked"], of_the_plain_box["checked"], "the cells the save adds make no difference to the check: {saved}");
    }
    assert_eq!(parts_of_blocks(&file_of(&dir, "typed.vsdx")), (Vec::new(), 1));
}
