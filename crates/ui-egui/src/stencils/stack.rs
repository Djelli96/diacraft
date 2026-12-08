//! The stack of stencil titles (and -22): the order the person gave the stencils, and the place
//! each title row stands.
//!
//! **Quick Shapes stays first**, the results of a search come after it, and then the stencils: in the engine's order until
//! the person moves one, and then in the order they made, with a stencil opened later at the end. The order is the window's; the drawing and the
//! stencil files are not changed by it. The Quick Shapes stencil gathers the groups in the same order.

use std::collections::HashMap;

use super::{Kind, StencilInfo};

/// The ids of the stencils of `list` that can be moved, in the order they stand: every stencil but the gathered ones.
pub fn movable(list: &[StencilInfo]) -> Vec<String> {
    list.iter().filter(|s| !s.is_gathered()).map(|s| s.id.clone()).collect()
}

/// `list` in the order the rows stand: the Quick Shapes stencil, the search results, then the stencils as the list has them.
pub fn rows(list: &[StencilInfo]) -> impl Iterator<Item = &StencilInfo> {
    let kind = |k: Kind| list.iter().filter(move |s| s.kind == k);
    kind(Kind::Quick).chain(kind(Kind::Search)).chain(kind(Kind::Normal))
}

/// Puts the stencils of `list` in the order `order` names, those it does not name after them in the order they had; and the masters of each
/// gathered stencil in the order of the stencils they are in. The gathered stencils stay where they are.
pub fn put_in_order(list: &mut [StencilInfo], order: &[String]) {
    if order.is_empty() {
        return;
    }
    let ranks: HashMap<&str, usize> = order.iter().enumerate().map(|(at, id)| (id.as_str(), at)).collect();
    let (stencils, gathered) = {
        // The gathered stencils are after the others in the window's list: the cut between them is where the first one stands.
        let cut = list.iter().position(StencilInfo::is_gathered).unwrap_or(list.len());
        list.split_at_mut(cut)
    };
    stencils.sort_by_key(|s| ranks.get(s.id.as_str()).copied().unwrap_or(usize::MAX));
    let places: HashMap<String, usize> = stencils.iter().enumerate().map(|(at, s)| (s.id.clone(), at)).collect();
    for s in gathered {
        // A stable sort: the masters of one stencil keep their order.
        s.masters.sort_by_key(|m| m.home.as_ref().and_then(|h| places.get(&h.id)).copied().unwrap_or(usize::MAX));
    }
}

/// `order` with the stencil `id` moved to the place `to` (0 the first), clamped to the end; `None` when `id` is not in it.
pub fn moved(order: &[String], id: &str, to: usize) -> Option<Vec<String>> {
    let from = order.iter().position(|o| o == id)?;
    let mut out = order.to_vec();
    let item = out.remove(from);
    out.insert(to.min(out.len()), item);
    Some(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::stencils::{Home, MasterInfo};

    fn stencil(id: &str, kind: Kind) -> StencilInfo {
        StencilInfo {
            id: id.into(),
            name: id.into(),
            builtin: true,
            category: None,
            folders: Vec::new(),
            also: Vec::new(),
            masters: Vec::new(),
            patterns: Vec::new(),
            kind,
            quick: 0,
            customized: false,
        }
    }

    fn master(id: &str, home: &str) -> MasterInfo {
        MasterInfo {
            id: id.into(),
            name: id.into(),
            width: 1.0,
            height: 1.0,
            one_d: false,
            autoconnect: true,
            part: false,
            report: false,
            stencil: None,
            member_of: None,
            icon: false,
            home: Some(Home { id: home.into(), name: home.into() }),
            ends: None,
            prompt: None,
            pattern: None,
        }
    }

    fn ids(list: &[StencilInfo]) -> Vec<&str> {
        list.iter().map(|s| s.id.as_str()).collect()
    }

    #[test]
    fn the_order_the_person_made_holds_and_a_new_stencil_goes_after_it() {
        let mut quick = stencil("quick", Kind::Quick);
        quick.masters = vec![master("a1", "a"), master("b1", "b"), master("b2", "b"), master("c1", "c")];
        let mut list = vec![stencil("a", Kind::Normal), stencil("b", Kind::Normal), stencil("c", Kind::Normal), quick];
        assert_eq!(movable(&list), ["a", "b", "c"]);
        put_in_order(&mut list, &[]);
        assert_eq!(ids(&list), ["a", "b", "c", "quick"], "no order made is the engine's");
        put_in_order(&mut list, &["c".to_owned(), "a".to_owned(), "gone".to_owned()]);
        assert_eq!(ids(&list), ["c", "a", "b", "quick"], "b, not named, comes after");
        let gathered: Vec<&str> = list[3].masters.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(gathered, ["c1", "a1", "b1", "b2"], "the groups in the stencils' order, each in its own");
        let shown: Vec<&str> = rows(&list).map(|s| s.id.as_str()).collect();
        assert_eq!(shown, ["quick", "c", "a", "b"], "Quick Shapes first");
    }

    #[test]
    fn a_stencil_is_moved_to_a_place_and_no_further_than_the_end() {
        let order: Vec<String> = ["a", "b", "c"].iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(moved(&order, "c", 0).unwrap(), ["c", "a", "b"]);
        assert_eq!(moved(&order, "a", 1).unwrap(), ["b", "a", "c"]);
        assert_eq!(moved(&order, "a", usize::MAX).unwrap(), ["b", "c", "a"]);
        assert_eq!(moved(&order, "z", 0), None);
    }
}
