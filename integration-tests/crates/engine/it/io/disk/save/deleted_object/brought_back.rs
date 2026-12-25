//! What an Undo or a Redo brings back after a save, or what a copy of a page shows, leads in the saved `.vsdx` and `.vsdm` to its own part: its document, its object, its picture or its link
//! (`docs/commands/file.md`). No shape leads to another shape's part, no such save is refused, and none has a warning.

use std::collections::BTreeMap;

use diacraft_testkit::embedded_documents::metafile;
use diacraft_testkit::package::{Pkg, cell};

use super::*;

use Holds::{LinkedPictures, Objects, Pictures};
use On::{Duplicate as TheCopy, Original};
use Step::{
    Container, Convert, Cut, DeleteHolder, DeleteLayer, DeletePage, DeleteShapes, Draw, Duplicate, Group, InsertAtBack, Layer, Redo, Save, Undo,
};

/// The address the linked object leads to, and the two that linked pictures lead to.
const LINK: &str = "file:///C:/Users/ann/plan.docx";
const PHOTOS: [&str; 2] = ["file:///C:/Users/ann/a.png", "file:///C:/Users/ann/b.png"];

/// What the first page of the drawing holds, beside the rectangle 7.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holds {
    /// An embedded document (shape 5), an OLE object (6), a linked object (9) and a plain picture beside them (10).
    Objects,
    /// Two plain pictures, a (5) and b (6).
    Pictures,
    /// Two linked pictures, a (5) and b (6).
    LinkedPictures,
}

/// The page a step is made on.
#[derive(Clone, Copy, Debug)]
enum On {
    Original,
    Duplicate,
}

/// One thing a person does.
#[derive(Clone, Copy, Debug)]
enum Step {
    Save,
    /// The shapes of the first page that show something, grouped, put on a layer of their own, or put in a container.
    Group,
    Layer,
    Container,
    /// Duplicate Page of the first page.
    Duplicate,
    /// A shape drawn on the copy.
    Draw,
    DeletePage(On),
    DeleteShapes(On),
    Cut(On),
    /// The group or the container, with what it holds.
    DeleteHolder(On),
    DeleteLayer(On),
    Convert(On),
    /// A picture inserted from a file, sent to the back.
    InsertAtBack(On),
    Undo,
    Redo,
}

/// One run of the steps: the session, what each shape shows by its `ID`, the copy of the first page, and the group or container made.
struct Run {
    desk: Desk,
    shows: BTreeMap<u32, &'static str>,
    copy: Option<u64>,
    holder: Option<u64>,
}

impl Run {
    fn page(&self, on: On) -> u64 {
        match on {
            Original => 1,
            TheCopy => self.copy.unwrap(),
        }
    }

    /// The `ID`s of the shapes of the page's own list that show something, or hold shapes.
    fn showing(&self, page: u64) -> Vec<u32> {
        let page = self.desk.doc().page(u32::try_from(page).unwrap()).unwrap();
        page.shapes.iter().filter(|shape| shape.foreign.is_some() || !shape.children.is_empty()).map(|shape| shape.id).collect()
    }

    fn run(&mut self, id: &str, params: Value) -> Value {
        self.desk.run(id, params)
    }

    fn step(&mut self, step: Step) {
        match step {
            // A save is looked at where it is made (`case`).
            Save => {}
            Group | Container => {
                let ids = self.showing(1);
                let command = if matches!(step, Group) { "shape.group" } else { "container.add" };
                self.holder = self.run(command, json!({ "ids": ids, "page": 1 }))["id"].as_u64();
            }
            Layer => {
                let ids = self.showing(1);
                self.run("layer.add", json!({ "page": 1, "name": "Letters" }));
                self.run("layer.assign", json!({ "page": 1, "ids": ids, "layers": ["Letters"] }));
            }
            Duplicate => self.copy = self.run("page.duplicate", json!({ "id": 1 }))["id"].as_u64(),
            Draw => {
                let page = self.page(TheCopy);
                self.run("shape.duplicate", json!({ "ids": [7], "page": page }));
            }
            DeletePage(on) => {
                let page = self.page(on);
                self.run("page.delete", json!({ "id": page }));
            }
            DeleteShapes(on) => {
                let page = self.page(on);
                let ids = self.showing(page);
                self.run("shape.delete", json!({ "ids": ids, "page": page }));
            }
            Cut(on) => {
                let page = self.page(on);
                let ids = self.showing(page);
                self.run("edit.cut", json!({ "ids": ids, "page": page }));
            }
            // The objects alone: a picture and a link stay as they are.
            Convert(on) => {
                let page = self.page(on);
                self.run("shape.convert_to_group", json!({ "ids": [5, 6], "page": page }));
            }
            DeleteHolder(on) => {
                let (page, holder) = (self.page(on), self.holder.unwrap());
                self.run("shape.delete", json!({ "ids": [holder], "page": page }));
            }
            DeleteLayer(on) => {
                let page = self.page(on);
                self.run("layer.delete", json!({ "page": page, "layer": "Letters", "shapes": "delete" }));
            }
            InsertAtBack(on) => {
                let page = self.page(on);
                let path = self.desk.dir.write("c.png", &png(3));
                let id = self.run("insert.picture", json!({ "path": path, "page": page, "x": 5.0, "y": 2.0 }))["id"].as_u64().unwrap();
                self.run("shape.order", json!({ "ids": [id], "to": "back", "page": page }));
                self.shows.insert(u32::try_from(id).unwrap(), "picture c");
            }
            Undo => {
                self.run("edit.undo", json!({}));
            }
            Redo => {
                self.run("edit.redo", json!({}));
            }
        }
    }

    /// Saves, and says what is wrong: a save refused, a warning, a loss the check found, or a shape of the file that does not lead where the drawing's does. → whether to go on.
    fn save(&mut self, what: &str, wrong: &mut Vec<String>) -> bool {
        let answer = match self.desk.s.execute("file.save", &json!({})) {
            Ok(answer) => answer,
            Err(refusal) => {
                wrong.push(format!("{what}: the save is refused: {refusal}"));
                return false;
            }
        };
        let warnings = answer["warnings"].as_array().cloned().unwrap_or_default();
        let speaks = |word: &&str| warnings.iter().any(|said| said.as_str().unwrap_or_default().contains(word));
        let checked = &answer["checked"];
        let clean = checked.is_null() || (checked["done"] == json!(true) && checked["classes"] == json!([]));
        if ["object", "part", "picture", "link"].iter().any(speaks) || !clean {
            wrong.push(format!("{what}: the save says {warnings:?} and {checked}"));
        }
        let mut drawn = Vec::new();
        for page in self.desk.doc().pages.iter() {
            for (shape, _) in page.shapes.walk().filter(|(shape, _)| shape.foreign.is_some()) {
                drawn.push((page.id, shape.id, self.shows.get(&shape.id).copied().unwrap_or("?")));
            }
        }
        drawn.sort_unstable();
        let (found, package) = (self.in_the_file(), self.desk.package());
        if found != drawn {
            let off: Vec<_> = found.iter().filter(|shape| !drawn.contains(shape)).collect();
            let missing: Vec<_> = drawn.iter().filter(|shape| !found.contains(shape)).collect();
            wrong.push(format!("{what}: (page, shape, leads to) is {off:?}, not {missing:?}"));
        }
        for (name, n) in [("the document", 1), ("the OLE object", 2)] {
            if drawn.iter().any(|&(_, _, shown)| shown == name) && package.part(&picture_part(n)) != Some(&metafile(40 + n as i32 * 10)[..]) {
                wrong.push(format!("{what}: the preview picture of {name} is not in the file"));
            }
        }
        true
    }

    /// Each shape of the saved file that shows something: its page, its `ID` and what its relationship leads to in the package.
    fn in_the_file(&self) -> Vec<(u32, u32, &'static str)> {
        let mut other = Session::isolated();
        run(&mut other, "file.open", json!({ "path": self.desk.dir.path(&self.desk.name) }));
        let package = self.desk.package();
        let mut found = Vec::new();
        for page in other.document().unwrap().pages.iter() {
            let rels = package.rels(page.part_name.as_deref().unwrap()).unwrap();
            for (shape, _) in page.shapes.walk() {
                let Some(foreign) = &shape.foreign else { continue };
                let row = rels.items.iter().find(|row| Some(row.id.as_str()) == foreign.rel_id.as_deref());
                let leads_to = match row {
                    None => "nothing",
                    Some(row) => match row.target.as_deref() {
                        Some(part) => package.part(part).map_or("a part that is not there", named),
                        None => [(LINK, "the link"), (PHOTOS[0], "the link to picture a"), (PHOTOS[1], "the link to picture b")]
                            .iter()
                            .find(|(address, _)| *address == row.target_raw)
                            .map_or("another address", |(_, name)| name),
                    },
                };
                found.push((page.id, shape.id, leads_to));
            }
        }
        found.sort_unstable();
        found
    }
}

/// A `Foreign` shape that shows a picture through the relationship `rel`.
fn picture(id: u32, rel: &str) -> String {
    let frame = [("PinX", "4"), ("PinY", "5"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")];
    let cells: String = frame.iter().map(|(name, value)| cell(name, value)).collect();
    format!(
        r#"<Shape ID="{id}" Type="Foreign">{cells}<ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="{rel}"/></ForeignData></Shape>"#
    )
}

/// The drawing of the type `kind` whose first page holds `holds`, and, with `plain`, a second page with the rectangle 8 alone, so that a page can go when no copy stays.
fn start(kind: &str, holds: Holds, plain: bool) -> (Vec<u8>, BTreeMap<u32, &'static str>) {
    let sheet = format!("{}{}", cell("PageWidth", "11"), cell("PageHeight", "8.5"));
    let kinds = Pkg::new()
        .default_type("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document")
        .default_type("bin", "application/vnd.openxmlformats-officedocument.oleObject")
        .default_type("emf", "image/x-emf")
        .default_type("png", "image/png");
    let (page, parts, shows) = match holds {
        Objects => {
            let shapes = format!("{}{}{}{}{}", object(5, "rId1"), object(6, "rId2"), rectangle(7), object(9, "rId3"), picture(10, "rId4"));
            let page = PageSpec::new(1, "Page-1")
                .shapes(&shapes)
                .rel("rId1", &package_type(), "../embeddings/document1.docx")
                .rel("rId2", &format!("{OD}oleObject"), "../embeddings/oleObject2.bin")
                .rel("rId4", &format!("{OD}image"), "../media/a.png");
            let held = [(format!("{DIR}/embeddings/document1.docx"), 1, FIRST), (format!("{DIR}/embeddings/oleObject2.bin"), 2, SECOND)];
            let parts = held.into_iter().fold(kinds, |parts, (name, n, text)| {
                parts.part_without_override(&name, document(text)).part_without_override(&picture_part(n), metafile(40 + n as i32 * 10)).rel(
                    &name,
                    "rId1",
                    &format!("{OD}image"),
                    &format!("../media/image{n}.emf"),
                )
            });
            let parts = parts.part_without_override(&format!("{DIR}/media/a.png"), png(1));
            let parts = parts.rel_external(PAGE1, "rId3", &format!("{OD}oleObject"), LINK);
            (page, parts, BTreeMap::from([(5, "the document"), (6, "the OLE object"), (9, "the link"), (10, "picture a")]))
        }
        Pictures => {
            let page = PageSpec::new(1, "Page-1")
                .shapes(&format!("{}{}{}", picture(5, "rId1"), picture(6, "rId2"), rectangle(7)))
                .rel("rId1", &format!("{OD}image"), "../media/a.png")
                .rel("rId2", &format!("{OD}image"), "../media/b.png");
            let parts =
                kinds.part_without_override(&format!("{DIR}/media/a.png"), png(1)).part_without_override(&format!("{DIR}/media/b.png"), png(2));
            (page, parts, BTreeMap::from([(5, "picture a"), (6, "picture b")]))
        }
        LinkedPictures => {
            let page = PageSpec::new(1, "Page-1").shapes(&format!("{}{}{}", picture(5, "rId1"), picture(6, "rId2"), rectangle(7)));
            let parts =
                kinds.rel_external(PAGE1, "rId1", &format!("{OD}image"), PHOTOS[0]).rel_external(PAGE1, "rId2", &format!("{OD}image"), PHOTOS[1]);
            (page, parts, BTreeMap::from([(5, "the link to picture a"), (6, "the link to picture b")]))
        }
    };
    let variant = diacraft_vsdx::Variant::from_extension(kind).unwrap();
    let builder = VsdxBuilder::new().document_type(variant.content_type()).page(page.sheet(&sheet)).with(parts);
    let builder = if plain { builder.page(PageSpec::new(2, "Page-2").sheet(&sheet).shapes(&rectangle(8))) } else { builder };
    (builder.build(), shows)
}

/// What the bytes of a part are, by name.
fn named(bytes: &[u8]) -> &'static str {
    let known = [
        ("the document", document(FIRST)),
        ("the OLE object", document(SECOND)),
        ("the preview of the document", metafile(50)),
        ("the preview of the OLE object", metafile(60)),
        ("picture a", png(1)),
        ("picture b", png(2)),
        ("picture c", png(3)),
    ];
    known.iter().find(|(_, held)| held == bytes).map_or("another part", |(name, _)| name)
}

/// The steps on a drawing of `holds`, saved as a file of the type `kind`, each Save of them looked at.
fn case(kind: &str, holds: Holds, plain: bool, steps: &[Step], wrong: &mut Vec<String>) {
    let (bytes, shows) = start(kind, holds, plain);
    let mut run = Run { desk: Desk::opened(&format!("start.{kind}"), &bytes), shows, copy: None, holder: None };
    for (at, step) in steps.iter().enumerate() {
        if matches!(step, Save) {
            if !run.save(&format!("{kind}, {holds:?}, {:?}", &steps[..=at]), wrong) {
                return;
            }
        } else {
            run.step(*step);
        }
    }
}

/// Each of `rows` for both types.
fn table(holds: Holds, plain: bool, rows: &[&[Step]], wrong: &mut Vec<String>) {
    for kind in ["vsdx", "vsdm"] {
        for steps in rows {
            case(kind, holds, plain, steps, wrong);
        }
    }
}

#[track_caller]
fn assert_nothing_wrong(wrong: &[String]) {
    assert!(wrong.is_empty(), "{} saves are wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// A page comes back after a save made without it, while a copy of it is in the file.
#[test]
fn a_page_that_comes_back_beside_its_copy_leads_to_its_own_parts() {
    let mut wrong = Vec::new();
    let rows: [&[Step]; 6] = [
        &[Save, Duplicate, Save, DeletePage(Original), Save, Undo, Save],
        &[Save, Duplicate, Save, Draw, Save, DeletePage(Original), Save, Undo, Save],
        &[Save, Duplicate, DeletePage(Original), Save, Undo, Save],
        &[Save, Duplicate, Draw, DeletePage(Original), Save, Undo, Save],
        &[Save, Duplicate, Save, DeletePage(Original), Save, Undo, Save, Redo, Save, Undo, Save],
        &[Save, Duplicate, Save, DeletePage(Original), Save, Undo, Redo, Undo, Save],
    ];
    table(Objects, false, &rows, &mut wrong);
    let grouped: [&[Step]; 3] = [
        &[Group, Save, Duplicate, Save, DeletePage(Original), Save, Undo, Save],
        &[Group, Save, Duplicate, DeletePage(Original), Save, Undo, Save, Redo, Save, Undo, Save],
        &[Group, Save, Duplicate, Save, DeletePage(Original), Save, Undo, Redo, Undo, Save],
    ];
    table(Objects, false, &grouped, &mut wrong);
    assert_nothing_wrong(&wrong);
}

/// A page comes back and no page of the file shows what it shows.
#[test]
fn a_page_that_comes_back_with_no_other_holder_leads_to_its_own_parts() {
    let mut wrong = Vec::new();
    let rows: [&[Step]; 3] = [
        &[Save, DeletePage(Original), Save, Undo, Save],
        &[Save, Duplicate, Save, DeletePage(Original), DeletePage(TheCopy), Save, Undo, Undo, Save],
        &[Save, Duplicate, Save, DeletePage(Original), Save, DeletePage(TheCopy), Save, Undo, Save, Undo, Save],
    ];
    table(Objects, true, &rows, &mut wrong);
    let grouped: [&[Step]; 3] = [
        &[Group, Save, DeletePage(Original), Save, Undo, Save],
        &[Group, Save, Duplicate, Save, DeletePage(Original), DeletePage(TheCopy), Save, Undo, Undo, Save],
        &[Group, Save, Duplicate, Save, DeletePage(Original), Save, DeletePage(TheCopy), Save, Undo, Save, Undo, Save],
    ];
    table(Objects, true, &grouped, &mut wrong);
    assert_nothing_wrong(&wrong);
}

/// Every other way of taking a shape away and bringing it back, with a copy of the page and without, and a page that comes back before any save.
#[test]
fn the_other_ways_of_coming_back_lead_to_the_same_parts() {
    let mut wrong = Vec::new();
    let rows: [&[Step]; 9] = [
        &[Save, DeleteShapes(Original), Save, Undo, Save, Redo, Save, Undo, Save],
        &[Save, Cut(Original), Save, Undo, Save, Redo, Save, Undo, Save],
        &[Group, Save, DeleteHolder(Original), Save, Undo, Save, Redo, Save, Undo, Save],
        &[Layer, Save, DeleteLayer(Original), Save, Undo, Save, Redo, Save, Undo, Save],
        &[Container, Save, DeleteHolder(Original), Save, Undo, Save, Redo, Save, Undo, Save],
        &[Save, Convert(Original), Save, Undo, Save, Redo, Save, Undo, Save],
        &[Save, DeleteShapes(Original), Undo, Save],
        &[Save, DeletePage(Original), Undo, Save],
        &[Save, Duplicate, Save, DeletePage(Original), Undo, Save],
    ];
    table(Objects, true, &rows, &mut wrong);
    let copied: [&[Step]; 8] = [
        &[Save, Duplicate, Save, DeleteShapes(Original), Save, Undo, Save, Redo, Save, Undo, Save],
        &[Save, Duplicate, Save, DeleteShapes(TheCopy), Save, Undo, Save, Redo, Save, Undo, Save],
        &[Save, Duplicate, Save, Cut(TheCopy), Save, Undo, Save, Redo, Save, Undo, Save],
        &[Group, Save, Duplicate, Save, DeleteHolder(TheCopy), Save, Undo, Save],
        &[Layer, Save, Duplicate, Save, DeleteLayer(Original), Save, Undo, Save],
        &[Container, Save, Duplicate, Save, DeleteHolder(Original), Save, Undo, Save],
        &[Save, Duplicate, Save, Convert(TheCopy), Save, Undo, Save],
        &[Save, Duplicate, Save, DeletePage(TheCopy), Save, Undo, Save],
    ];
    table(Objects, false, &copied, &mut wrong);
    assert_nothing_wrong(&wrong);
}

/// A page and its copy lose what they show one after the other, and a copy of a copy stands by.
#[test]
fn pages_that_lost_the_same_parts_one_after_the_other_get_them_back() {
    let mut wrong = Vec::new();
    let rows: [&[Step]; 4] = [
        &[Save, Duplicate, Save, DeletePage(Original), Save, DeleteShapes(TheCopy), Save, Undo, Undo, Save],
        &[Save, Duplicate, Save, DeleteShapes(TheCopy), Save, DeletePage(Original), Save, Undo, Undo, Save],
        &[Save, Duplicate, Save, DeleteShapes(Original), Save, DeletePage(TheCopy), Save, Undo, Undo, Save],
        &[Save, Duplicate, Save, DeleteShapes(Original), Save, DeleteShapes(TheCopy), Save, Undo, Save, Undo, Save],
    ];
    table(Objects, false, &rows, &mut wrong);
    // The second Duplicate Page copies the first page again, and puts the newer copy beside it.
    let three: [&[Step]; 3] = [
        &[Save, Duplicate, Save, Duplicate, Save, DeletePage(Original), Save, DeletePage(TheCopy), Save, Undo, Save, Undo, Save],
        &[Save, Duplicate, Save, Duplicate, Save, DeletePage(TheCopy), Save, DeletePage(Original), Save, Undo, Save, Undo, Save],
        &[Save, Duplicate, Save, Duplicate, Save, DeletePage(Original), DeletePage(TheCopy), Save, Undo, Undo, Save],
    ];
    table(Objects, false, &three, &mut wrong);
    assert_nothing_wrong(&wrong);
}

/// A picture new to a page, at the back of it, takes no `Id` that another shape of the page names.
#[test]
fn a_new_picture_at_the_back_leaves_every_shape_its_own_part() {
    let mut wrong = Vec::new();
    let rows: [&[Step]; 4] = [
        &[InsertAtBack(Original), Duplicate, DeletePage(Original), Save, Undo, Save],
        &[Save, InsertAtBack(Original), Save, Duplicate, Save, DeletePage(Original), Save, Undo, Save],
        &[Duplicate, InsertAtBack(TheCopy), DeletePage(Original), Save, Undo, Save],
        &[Save, Duplicate, Save, InsertAtBack(TheCopy), Save, DeletePage(Original), Save, Undo, Save],
    ];
    for holds in [Pictures, LinkedPictures, Objects] {
        table(holds, false, &rows, &mut wrong);
    }
    assert_nothing_wrong(&wrong);
}

/// The save after the save that gave a copy of a page its rows is not refused.
#[test]
fn a_second_save_after_a_picture_at_the_back_and_a_copy_is_not_refused() {
    let mut wrong = Vec::new();
    for holds in [Objects, Pictures, LinkedPictures] {
        table(holds, false, &[&[InsertAtBack(Original), Duplicate, Save, Save]], &mut wrong);
    }
    assert_nothing_wrong(&wrong);
}

/// The object's relationship leads to a part that the file never had: the copy of the page cannot be given it, and the save of the copy says so.
#[test]
fn a_shape_whose_relationship_leads_nowhere_is_not_saved_without_a_word() {
    let sheet = format!("{}{}", cell("PageWidth", "11"), cell("PageHeight", "8.5"));
    let page = PageSpec::new(1, "Page-1").sheet(&sheet).shapes(&object(5, "rId1")).rel("rId1", &format!("{OD}oleObject"), "../embeddings/gone.bin");
    let mut desk = Desk::opened("lost.vsdx", &VsdxBuilder::new().page(page).build());
    desk.run("page.duplicate", json!({ "id": 1 }));
    let answer = desk.run("file.save", json!({}));
    let said: Vec<&str> = answer["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let lost = "was saved without its embedded object: what it led to was not found";
    assert!(said.iter().any(|said| said.starts_with("1 shape of the page ") && said.ends_with(lost)), "{answer}");
}
