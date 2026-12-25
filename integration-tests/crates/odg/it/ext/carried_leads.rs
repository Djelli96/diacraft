//! The reader of an `.odg` notes which relationships of the VSDX package that rides in it a shape names: by the note a save tells an object that a person deleted
//! from one that was in the package before.

use std::sync::Arc;

use diacraft_doc::{Rel, VsdxHeld};
use diacraft_odg::{Limits, read};

use super::carry::written;
use crate::write::model::objects::model_ole::drawing;
use crate::write::plan::write_core::PNG;

const PAGE: &str = "/visio/pages/page1.xml";

#[test]
fn a_relationship_that_a_shape_names_is_noted_and_one_that_none_names_is_not() {
    // (A document that an `.odg` has no form for, which rides.)
    let mut doc = drawing(b"PK\x03\x04 a document".to_vec(), PNG.to_vec(), true);
    let mut held = VsdxHeld::clone(doc.vsdx.as_ref().unwrap());
    let loose = Rel { id: Arc::from("rId9"), target: Arc::from("../embeddings/loose.bin"), ..held.rels[0].clone() };
    held.rels.push(loose);
    doc.vsdx = Some(Arc::new(held));
    let (back, _) = read(&written(&doc), &Limits::default()).unwrap();
    let ids: Vec<&str> = back.vsdx.iter().flat_map(|held| held.rels.iter()).map(|row| &*row.id).collect();
    assert_eq!(ids, ["rId1", "rId9"], "both ride");
    assert!(back.named_leads.holds(PAGE, "rId1"), "the shape names it");
    assert!(!back.named_leads.holds(PAGE, "rId9"), "no shape names it");
    assert!(back.named_leads.had_part(PAGE));
}

#[test]
fn a_drawing_that_carries_no_package_has_no_note() {
    let (back, _) = read(&written(&crate::write::model::document::model_write::blank(1)), &Limits::default()).unwrap();
    assert!(back.named_leads.is_empty());
}
