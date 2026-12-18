//! **The name a shape that comes from a master goes by**.
//!
//! The first instance of a master on a page is named by the master's name alone, a later one `<name>.<ID>`. A drop, a paste, a duplicate and Change Shape take their names here, and nothing else
//! of DiaCraft's makes the name of a master's instance. The connector tool's own shape is no master's instance and is `Connector.<ID>`.
//!
//! **What holds a name** is a shape of the page, at any depth (a deleted member of a master apart), whose `Name` is exactly that name, letter case included. A `<name>.<ID>` name never holds the name. Which names a page holds is
//! asked of the page's index (`page_index.rs`), which keeps them chunk by chunk, so that a drop on a page of many shapes reads only the chunks that may hold the name (`drop_page_scan`).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Master, Shape};

use super::remap::renamed;

/// The most characters of a master's name an instance's name takes.
const MOST_CHARS: usize = 200;

/// The name a master's instances go by before an `ID` is put after it: no control character, no more than [`MOST_CHARS`] characters, and "Shape" for a name that is empty or only spaces.
pub(crate) fn base_name(master: &str) -> String {
    let clean: String = master.chars().filter(|c| !c.is_control()).take(MOST_CHARS).collect();
    if clean.trim().is_empty() { "Shape".to_owned() } else { clean }
}

/// The [`base_name`] of a master of the drawing: of its `Name`, else its `NameU`.
pub(crate) fn of_master(master: &Master) -> String {
    base_name(master.name.as_deref().or(master.name_u.as_deref()).unwrap_or(""))
}

/// Whether a shape of page `page` has exactly the `Name` `name`, the shape `except` and what is in it apart.
fn page_holds(doc: &Document, page: u32, name: &str, except: Option<u32>) -> bool {
    doc.page(page).is_some_and(|p| super::page_index::ask(|index| index.holds_name(&p.shapes, name, except)))
}

/// `<base>.<id>`, the name of an instance of a master that cannot take the master's name alone.
pub(crate) fn numbered(base: &str, id: u32) -> Arc<str> {
    Arc::from(format!("{base}.{id}"))
}

/// The name of the instance of the master called `master` that takes the `ID` `id` on page `page`, as the page is now: the master's name alone while no shape of the page holds it,
/// else `<name>.<id>`. The shape `except` does not count (Change Shape: the shape being renamed).
pub(crate) fn instance_name(doc: &Document, page: u32, master: &str, id: u32, except: Option<u32>) -> Arc<str> {
    let base = base_name(master);
    if page_holds(doc, page, &base, except) { numbered(&base, id) } else { Arc::from(base) }
}

/// Writes `name` as the shape's `Name` and as its `NameU`, and no `IsCustomName` (as built until the follow-up of the census settles the two).
pub(crate) fn set_name(shape: &mut Shape, name: Arc<str>) {
    shape.name = Some(Arc::clone(&name));
    shape.name_u = Some(name);
}

/// Whether a shape's name is one DiaCraft or another program gave it by itself, so that a Change Shape gives it a new one: its master's name alone, or a name that ends in a point and
/// its `ID`. `master` is the master the shape comes from, `None` for a shape of none.
pub(crate) fn is_automatic(name: &str, id: u32, master: Option<&Master>) -> bool {
    name.ends_with(&format!(".{id}")) || master.is_some_and(|m| name == of_master(m))
}

/// The names of the copies one paste or duplicate makes. The page's names are asked once for each name, and each copy sees the names of the copies before it.
pub(crate) struct Copies {
    page: u32,
    /// The names the copied shapes that held their master's name alone had, by the `ID` each had.
    plain: HashMap<u32, Arc<str>>,
    /// The names the page, or a copy made before, is known to hold.
    held: HashSet<Arc<str>>,
}

impl Copies {
    /// The names of copies made on page `page`. `plain` gives, by `ID`, the name of each shape copied that holds its master's name alone.
    pub(crate) fn new(page: u32, plain: HashMap<u32, Arc<str>>) -> Self {
        Self { page, plain, held: HashSet::new() }
    }

    fn holds(&mut self, doc: &Document, name: &Arc<str>) -> bool {
        let held = self.held.contains(name) || page_holds(doc, self.page, name, None);
        if held {
            self.held.insert(Arc::clone(name));
        }
        held
    }

    /// Names the copy of the shape that had the `ID` `old`. A copy of a shape that held its master's name alone takes it where no shape holds it, and `<name>.<new ID>` where one does
    /// Any other name that ends in the `ID` it was copied from ends in the copy's, and every other name is kept (as built). `doc` is the drawing before the copies
    /// are put on the page.
    pub(crate) fn name(&mut self, doc: &Document, copy: &mut Shape, old: u32) {
        let new = copy.id;
        let plain = self.plain.get(&old).filter(|plain| copy.name.as_ref() == Some(plain)).map(Arc::clone);
        if let Some(plain) = plain {
            if self.holds(doc, &plain) {
                copy.name_u = copy.name_u.take().map(|u| renamed(&u, old, new).map_or_else(|| numbered(&u, new), Arc::from));
                copy.name = Some(numbered(&plain, new));
            }
        } else {
            for slot in [&mut copy.name, &mut copy.name_u] {
                if let Some(changed) = slot.as_deref().and_then(|n| renamed(n, old, new)) {
                    *slot = Some(Arc::from(changed));
                }
            }
        }
        if let Some(name) = &copy.name
            && !copy.del
        {
            self.held.insert(Arc::clone(name));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The name a master's instances go by.
    #[test]
    fn a_masters_base_name_is_clean_cut_and_never_empty() {
        assert_eq!(base_name("Rectangle"), "Rectangle");
        assert_eq!(base_name(""), "Shape");
        assert_eq!(base_name("   "), "Shape");
        assert_eq!(base_name("\u{7}\n"), "Shape");
        assert_eq!(base_name("a\u{0}b"), "ab");
        assert_eq!(base_name(&"x".repeat(500)).chars().count(), 200);
        assert_eq!(base_name(&"é".repeat(500)).chars().count(), 200);
    }

    /// On a drawing built by hand: the page's names, at any depth, as written, the shape asked about apart.
    #[test]
    fn a_name_is_held_by_any_shape_of_the_page_but_the_one_excepted() {
        let mut doc = Document::new_blank();
        let page = doc.pages.get(0).map(|p| p.id).unwrap_or_default();
        let mut group = Shape::new(1);
        let mut member = Shape::new(2);
        set_name(&mut member, Arc::from("Member"));
        group.children.push(Arc::new(member));
        set_name(&mut group, Arc::from("Group"));
        crate::draw::page_mut(&mut doc, page).into_iter().for_each(|p| p.push_shape(Arc::new(group.clone())));
        assert_eq!(&*instance_name(&doc, page, "Member", 9, None), "Member.9", "a member holds it");
        assert_eq!(&*instance_name(&doc, page, "member", 9, None), "member", "letter case counts");
        assert_eq!(&*instance_name(&doc, page, "Group", 9, Some(1)), "Group", "the shape itself does not");
        assert_eq!(&*instance_name(&doc, page, "Member", 9, Some(1)), "Member", "nor what is in it");
        assert_eq!(&*instance_name(&doc, page, "Member", 9, Some(2)), "Member", "the member excepted");
        assert_eq!(&*instance_name(&doc, 77, "Group", 9, None), "Group", "a page that is not there holds nothing");
    }

    /// A member a drawing marks deleted (`Del`) is no shape of the page: it holds no name.
    #[test]
    fn a_deleted_member_holds_nothing() {
        let mut doc = Document::new_blank();
        let page = doc.pages.get(0).map(|p| p.id).unwrap_or_default();
        let mut group = Shape::new(1);
        let mut gone = Shape::new(2);
        set_name(&mut gone, Arc::from("Member"));
        gone.del = true;
        let mut inner = Shape::new(3);
        set_name(&mut inner, Arc::from("Separator"));
        gone.children.push(Arc::new(inner));
        group.children.push(Arc::new(gone));
        crate::draw::page_mut(&mut doc, page).into_iter().for_each(|p| p.push_shape(Arc::new(group.clone())));
        assert_eq!(&*instance_name(&doc, page, "Member", 9, None), "Member");
        assert_eq!(&*instance_name(&doc, page, "Separator", 9, None), "Separator", "nor what is in it");
    }

    /// By the same rule: a cut name and "Shape" are compared as they are written.
    #[test]
    fn the_cut_name_is_the_one_compared() {
        let mut doc = Document::new_blank();
        let page = doc.pages.get(0).map(|p| p.id).unwrap_or_default();
        let long = "y".repeat(300);
        let first = instance_name(&doc, page, &long, 1, None);
        assert_eq!(first.chars().count(), 200);
        let mut shape = Shape::new(1);
        set_name(&mut shape, first);
        let mut empty = Shape::new(2);
        set_name(&mut empty, instance_name(&doc, page, " ", 2, None));
        assert_eq!(empty.name.as_deref(), Some("Shape"));
        for one in [shape, empty] {
            crate::draw::page_mut(&mut doc, page).into_iter().for_each(|p| p.push_shape(Arc::new(one.clone())));
        }
        assert_eq!(instance_name(&doc, page, &long, 3, None).chars().count(), 202);
        assert_eq!(&*instance_name(&doc, page, "", 3, None), "Shape.3");
    }
}
