use std::sync::Arc;

use super::*;

fn el(name: &str, children: Vec<RawNode>) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(name), attrs: diacraft_doc::RawAttrs::new(), children })
}

fn chain(node: &RawNode) -> Option<(Vec<&str>, String)> {
    chain_of(node).map(|(_, c)| (c.containers, format!("{:?}", c.node)))
}

/// The containers of an entry are the ones the writer finds in a part it makes (the body and the drawing, the master styles), outermost first, whatever prefix they are written
/// with; what stands in the first one that is not one of them is what is kept.
#[test]
fn an_entry_is_a_chain_of_containers_and_what_is_kept_in_the_last() {
    let note = el("x:note", vec![]);
    let through = el("o:document-content", vec![el("o:body", vec![el("o:drawing", vec![note.clone()])])]);
    let (containers, leaf) = chain(&through).unwrap();
    assert_eq!(containers, ["body", "drawing"]);
    assert!(leaf.contains("x:note"), "{leaf}");
    // A child of the root itself: no container.
    let scripts = el("office:document-content", vec![note.clone()]);
    assert_eq!(chain(&scripts).unwrap().0, Vec::<&str>::new());
    // The styles part.
    let styles = el("office:document-styles", vec![el("office:master-styles", vec![note.clone()])]);
    assert_eq!(chain(&styles).unwrap().0, ["master-styles"]);
    // What the reader reads into fields is no container to put a thing in: a master page and a layer set are not placed.
    for name in ["style:master-page", "draw:layer-set"] {
        let into_fields = el("office:document-styles", vec![el("office:master-styles", vec![el(name, vec![note.clone()])])]);
        assert!(chain_of(&into_fields).is_none(), "{name}");
    }
    // Not one chain: a wrapper with two children, or none, and a node that is no element.
    assert!(chain_of(&el("office:document-content", vec![note.clone(), note.clone()])).is_none());
    assert!(chain_of(&el("office:document-content", vec![])).is_none());
    assert!(chain_of(&RawNode::Text(Arc::from("t"))).is_none());
}

/// A container is found by the local names of the path, each among the children of the one before it; a path that leaves the tree finds nothing.
#[test]
fn a_container_is_found_by_its_local_names() {
    let drawing = El { name: "o:drawing".to_owned(), ..El::default() };
    let body = El { name: "o:body".to_owned(), attrs: Vec::new(), children: vec![Node::El(drawing)] };
    let mut root = El { name: "o:root".to_owned(), attrs: Vec::new(), children: vec![Node::Text("x".to_owned()), Node::El(body)] };
    assert_eq!(container_mut(&mut root, &[]).unwrap().name, "o:root");
    assert_eq!(container_mut(&mut root, &["body", "drawing"]).unwrap().name, "o:drawing");
    assert!(container_mut(&mut root, &["drawing"]).is_none());
    assert!(container_mut(&mut root, &["body", "nothing"]).is_none());
}
