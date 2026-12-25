//! The content of a page or master part for a page or master the edit added.

use diacraft_doc::{Connects, Ext, ShapeList};
use diacraft_opc::xml::Node;

use crate::write::R;
use crate::write::from_model::model;
use crate::write::trees::build::{self, rest_of};
use crate::write::trees::parts::Tree;

/// A page or master part for a page or master the edit added: the shapes and the connects, in the standard root, **with what the item keeps of its part** (its slot's entries for the root,
/// the `Shapes` and the `Connects`: the nodes beside the shapes and the rows, and the prefixes the root declared for them), as the model writer writes them (`model.rs`). A master brought from a
/// stencil keeps those (`Master::leave_package`), and a part written without them would lose them; an item with none is the part it always was.
pub(super) fn new_content<T: Default + Clone + PartialEq>(root: &str, shapes: &ShapeList, connects: &Connects, ext: &Ext<T>) -> R<Tree> {
    // A derived record is never written.
    let connects = &connects.written();
    let _room = build::PartRoom::enter(0, 0);
    let (root_kept, shapes_kept, connects_kept) = (rest_of(ext, root), rest_of(ext, "Shapes"), rest_of(ext, "Connects"));
    let _r = build::ForeignR::enter(root_kept);
    let mut children = Vec::new();
    if !shapes.is_empty() || shapes_kept.is_some() {
        children.push(Node::El(build::shapes_el_with(shapes, 0, shapes_kept)?));
    }
    if !connects.is_empty() || connects_kept.is_some() {
        children.push(Node::El(build::connects_el_with(connects, connects_kept)?));
    }
    Ok(Tree::new(model::root_el(root, true, children, root_kept)?))
}
