use diacraft_doc::RawAttrs;

use super::*;

const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const THUMBNAIL: &str = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail";

fn part(format: Format, name: &str, role: PartRole) -> Arc<Part> {
    Arc::new(Part {
        format,
        name: Arc::from(name),
        media_type: Arc::from("image/x-emf"),
        role,
        manifest: RawAttrs::new(),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(name.as_bytes()),
    })
}

fn row(source: &str, id: &str, kind: &str, target: &str) -> Rel {
    Rel { source: Arc::from(source), id: Arc::from(id), kind: Arc::from(kind), target: Arc::from(target), external: false }
}

fn holding(parts: Vec<Arc<Part>>, rels: Vec<Rel>) -> Document {
    let emf = |part: &str| ContentTypeRow::Override { part: Arc::from(part), content_type: Arc::from("image/x-emf") };
    let content_types = vec![emf("/docProps/thumbnail.emf"), emf("/visio/media/image1.emf")];
    let mut doc = Document::empty();
    doc.parts = SharedVec::from_vec(parts);
    doc.vsdx = Some(Arc::new(VsdxHeld { rels, content_types, ..VsdxHeld::default() }));
    doc
}

fn names(doc: &Document) -> Vec<&str> {
    doc.parts.iter().map(|part| &*part.name).collect()
}

fn ids(doc: &Document) -> Vec<&str> {
    doc.vsdx.iter().flat_map(|held| held.rels.iter()).map(|row| &*row.id).collect()
}

#[test]
fn the_picture_goes_with_its_relationship_and_its_type_and_the_other_parts_stay() {
    let picture = part(Format::Vsdx, "/docProps/Thumbnail.emf", PartRole::Thumbnail);
    let other = part(Format::Vsdx, "/visio/media/image1.emf", PartRole::Other);
    let rels = vec![row("/", "rId1", THUMBNAIL, "docProps/thumbnail.emf"), row("/", "rId2", IMAGE, "visio/media/image1.emf")];
    let doc = holding(vec![picture, other], rels);
    assert!(is_held(&doc));
    let less = without(&doc);
    assert!(!is_held(&less));
    assert_eq!((names(&less), ids(&less)), (vec!["/visio/media/image1.emf"], vec!["rId2"]));
    let typed = |doc: &Document| doc.vsdx.as_ref().map(|held| held.content_types.len());
    assert_eq!((typed(&doc), typed(&less)), (Some(2), Some(1)));
}

#[test]
fn a_picture_that_a_page_shows_too_stays() {
    let shown = row("/visio/pages/page1.xml", "rId4", IMAGE, "../../docProps/thumbnail.emf");
    let rels = vec![row("/", "rId1", THUMBNAIL, "docProps/thumbnail.emf"), shown];
    let doc = holding(vec![part(Format::Vsdx, "/docProps/thumbnail.emf", PartRole::Thumbnail)], rels);
    let less = without(&doc);
    assert_eq!((names(&less), ids(&less)), (vec!["/docProps/thumbnail.emf"], vec!["rId1", "rId4"]));
}

#[test]
fn the_picture_of_an_opendocument_package_goes_and_the_rows_of_the_other_package_stay() {
    let picture = part(Format::Odf, "Thumbnails/thumbnail.png", PartRole::Thumbnail);
    let other = part(Format::Odf, "Basic/script-lc.xml", PartRole::MacroProject);
    let doc = holding(vec![picture, other], vec![row("/", "rId1", THUMBNAIL, "docProps/thumbnail.emf")]);
    let less = without(&doc);
    assert_eq!((names(&less), ids(&less)), (vec!["Basic/script-lc.xml"], vec!["rId1"]));
}
