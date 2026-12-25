//! What a connector names the connection points of a group by, as the group's entry in DiaCraft's document file says it (item 5).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::xml::El;

/// The attribute of a group's entry that says which standard glue id (0 top, 1 right, 2 bottom, 3 left) each of the group's first four connection rows is on (
/// item 5): four numbers, the id of row 0 first. Written for a group whose rows are the four side middles in another order than DiaCraft's basic shapes have them.
const ATTR_SIDES: &str = "sides";

/// The attribute of a group's entry that says the group's `draw:glue-point` elements are its own connection points, row *r* with the id *r* + 4, by the value [`OWN`]: what `diacraft:glue` says on the
/// style of any other shape.
const ATTR_GLUE: &str = "glue";

/// The one value of [`ATTR_GLUE`].
const OWN: &str = "own";

/// What a connector names the connection points of a group by, where the fixed map does not say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GroupGlue {
    /// The first four rows are on the middles of the four sides, each on the side whose standard id stands at its place here.
    Sides([u32; 4]),
    /// Each row has an element of its own in the group, row *r* the one with the id *r* + 4.
    Own,
}

/// What the connectors name the points of groups by, by the `ID` of the page and of the group.
pub(crate) type GroupGlues = Arc<HashMap<(u32, u32), GroupGlue>>;

impl GroupGlue {
    /// The glue id of the row `row`; `None` for a row that the map is the one to number.
    pub(crate) fn id(self, row: u32) -> Option<u32> {
        match self {
            GroupGlue::Sides(sides) => sides.get(usize::try_from(row).ok()?).copied(),
            GroupGlue::Own => row.checked_add(4),
        }
    }

    /// The attribute of the group's entry that says it.
    pub(crate) fn attr(self) -> (String, String) {
        match self {
            GroupGlue::Sides([a, b, c, d]) => (ATTR_SIDES.to_owned(), format!("{a} {b} {c} {d}")),
            GroupGlue::Own => (ATTR_GLUE.to_owned(), OWN.to_owned()),
        }
    }

    /// Whether the attribute `name` of a group's entry is one that says it.
    pub(crate) fn is_said_by(name: &str) -> bool {
        name == ATTR_SIDES || name == ATTR_GLUE
    }

    /// What the attributes of the entry `entry` say; `None` for an entry with neither, or with a value that is none.
    pub(crate) fn of_entry(entry: &El) -> Option<GroupGlue> {
        if entry.attr(ATTR_GLUE) == Some(OWN) {
            return Some(GroupGlue::Own);
        }
        entry.attr(ATTR_SIDES).and_then(parse_sides).map(GroupGlue::Sides)
    }
}

/// The ids an [`ATTR_SIDES`] value says: four numbers below 4, each once (a permutation of the four sides); nothing else reads.
fn parse_sides(text: &str) -> Option<[u32; 4]> {
    let mut out = [0u32; 4];
    let mut seen = [false; 4];
    let mut words = text.split_ascii_whitespace();
    for slot in &mut out {
        let id: u32 = words.next()?.parse().ok()?;
        let taken = seen.get_mut(usize::try_from(id).ok()?)?;
        if std::mem::replace(taken, true) {
            return None;
        }
        *slot = id;
    }
    words.next().is_none().then_some(out)
}

/// The glue id of row `row` of the group `group` of the page `page` where the save does not name it by the fixed map ([`GroupGlue`]); `None` for any other shape and row.
pub(crate) fn group_glue_id(glue: &GroupGlues, page: Option<u32>, group: u32, row: u32) -> Option<u32> {
    glue.get(&(page?, group))?.id(row)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/groups/group_glue/tests.rs"]
mod tests;
