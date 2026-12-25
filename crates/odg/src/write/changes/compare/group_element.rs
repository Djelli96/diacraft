//! Which shapes of the file are groups by their element.

use super::Pair;
use crate::write::elements::own;

impl Pair<'_> {
    /// Whether the element of the shape is a group's, a `draw:g`. **A shape that says it is a group and lists no member is written as the plain shape it draws** (an instance of a master, whose members
    /// it takes). DiaCraft's data on the style of that element says the type, and the style of a `draw:g` holds no such data. Such a shape is edited as any plain one.
    pub(super) fn is_group(&self) -> bool {
        let lists_none = self.base.shape.children.is_empty() && self.doc.shape.children.is_empty();
        own::is_group(self.base.shape) && !(self.in_file && lists_none)
    }
}
