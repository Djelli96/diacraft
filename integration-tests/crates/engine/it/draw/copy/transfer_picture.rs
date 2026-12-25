//! A picture moved to another page of the file and saved after its old page is deleted.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use diacraft_testkit::package::{OD, PageSpec, Pkg, VsdxBuilder, cell, shape};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::draw::shapes::edit_foreign::Dir;
use crate::run;

fn drawing_with_two_pages() -> Vec<u8> {
    let picture = r#"<Shape ID="7" Type="Foreign"><Cell N="PinX" V="6"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData></Shape>"#;
    let first =
        PageSpec::new(1, "P").shapes(&format!("{}{picture}", shape(6, &cell("PinX", "1")))).rel("rId1", &format!("{OD}image"), "../media/image1.png");
    let second = PageSpec::new(2, "Q").shapes(&shape(8, &cell("PinX", "1")));
    VsdxBuilder::new().page(first).page(second).with(Pkg::new().part("/visio/media/image1.png", "image/png", b"\x89PNG a private picture")).build()
}

#[test]
fn a_picture_moved_to_a_page_that_had_no_relationships_survives_saving_after_its_old_page_is_deleted() {
    let dir = Dir::new();
    let path = dir.path("pic.vsdx");
    std::fs::write(&path, drawing_with_two_pages()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let bytes = {
        let d = doc(&s);
        let shape = d.shape(&d.find_shape(Owner::Page(1), 7).unwrap()).unwrap();
        shape.foreign.as_ref().unwrap().picture.as_ref().unwrap().bytes.clone()
    };
    let moved = run(&mut s, "shape.transfer_page", json!({"page": 1, "to": 2, "ids": [7]}));
    let id = u32::try_from(moved["ids"][0].as_u64().unwrap()).unwrap();
    run(&mut s, "page.delete", json!({"id": 1}));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "file.open", json!({"path": path}));
    let d = doc(&s);
    let shape = d.shape(&d.find_shape(Owner::Page(2), id).unwrap()).unwrap();
    let picture = shape.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref()).map(|media| &*media.bytes);
    assert_eq!(picture, Some(&bytes[..]));
}
