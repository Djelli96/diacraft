use serde_json::json;

use super::*;
use crate::stencils::{parse, parse_available};

fn ids(folders: &[Folder<'_>]) -> Vec<String> {
    folders.iter().map(|f| f.id.to_owned()).collect()
}

fn open(id: &str, path: Value) -> Value {
    json!({"id": id, "name": id.to_uppercase(), "builtin": true, "category_path": path, "masters": [{"id": "m", "name": "M"}]})
}

fn closed(id: &str, path: Value, masters: u32) -> Value {
    json!({"id": id, "name": id.to_uppercase(), "category_path": path, "masters_total": masters})
}

#[test]
fn folders_are_alphabetical_with_the_last_ones_after_and_stencils_open_first() {
    let list = json!({
        "stencils": [
            open("open", json!([{"id": "g", "name": "General"}])),
            {"id": "file-1", "name": "Mine", "builtin": false, "masters": [{"id": "1", "name": "Box"}]}
        ],
        "available": [
            closed("z", json!([{"id": "x", "name": "Aids", "last": true}]), 1),
            closed("later", json!([{"id": "g", "name": "General"}]), 1),
            closed("net", json!([{"id": "n", "name": "network"}]), 1),
            closed("biz", json!([{"id": "b", "name": "Business"}, {"id": "c", "name": "Charts"}]), 1)
        ]
    });
    let (mut stencils, available) = (parse(&list), parse_available(&list));
    // A gathering of the window's own is in no folder and no list, whatever it says.
    let mut gathered = stencils[0].clone();
    gathered.kind = crate::stencils::Kind::Quick;
    gathered.id = "quick".to_owned();
    stencils.push(gathered);
    let tree = build(&stencils, &available);
    assert_eq!(ids(&tree.categories), ["b", "g", "n", "x"], "by name, letter case aside, with the last one last");
    assert!(tree.unfiled.is_empty(), "a stencil file is in no folder and no list");
    let general = &tree.categories[1];
    let got: Vec<(&str, bool)> = general.stencils.iter().map(|s| (s.id, s.open)).collect();
    assert_eq!(got, [("open", true), ("later", false)]);
    assert_eq!(ids(&tree.categories[0].folders), ["c"]);
    assert!(tree.categories[0].stencils.is_empty());
}

#[test]
fn nothing_to_see_makes_no_folder_and_an_id_is_listed_once() {
    let list = json!({
        "stencils": [
            {"id": "blank", "name": "Blank", "builtin": true, "category_path": [{"id": "b", "name": "B"}], "masters": []},
            open("twice", json!([{"id": "t", "name": "T"}]))
        ],
        "available": [
            closed("empty", json!([{"id": "e", "name": "E"}]), 0),
            closed("twice", json!([{"id": "u", "name": "U"}]), 1)
        ]
    });
    let (stencils, available) = (parse(&list), parse_available(&list));
    let tree = build(&stencils, &available);
    assert_eq!(ids(&tree.categories), ["t"]);
}

#[test]
fn a_list_with_no_folder_stays_a_plain_list_and_a_category_alone_is_one_folder() {
    let list = json!({"stencils": [
        {"id": "plain", "name": "Plain", "builtin": true, "masters": []},
        {"id": "old", "name": "Old", "builtin": true, "category": "Flowchart", "masters": [{"id": "m", "name": "M"}]}
    ]});
    let (stencils, available) = (parse(&list), parse_available(&list));
    let tree = build(&stencils, &available);
    assert_eq!(tree.unfiled.iter().map(|o| o.id).collect::<Vec<_>>(), ["plain"]);
    assert_eq!(ids(&tree.categories), ["Flowchart"]);
}

#[test]
fn a_path_is_cut_at_the_depth_limit_and_at_a_folder_that_is_not_one() {
    let long: Vec<Value> = (0..40).map(|i| json!({"id": format!("d{i}"), "name": format!("D{i}")})).collect();
    assert_eq!(path_of(&json!({"category_path": long})).len(), MAX_DEPTH);
    let broken = json!({"category": "Cat", "category_path": [{"id": "a", "name": "A"}, {"id": "", "name": "no id"}, {"id": "c", "name": "C"}]});
    assert_eq!(path_of(&broken).iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["a"]);
    // Nothing usable in the path: the category alone.
    assert_eq!(path_of(&json!({"category": "Cat", "category_path": [3, null]})).iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Cat"]);
    assert_eq!(path_of(&json!({"category_path": "not a list"})), []);
    // A name keeps no control character and no more than the window's name length.
    let long_name = "x".repeat(500);
    let path = path_of(&json!({"category_path": [{"id": "a\u{1b}", "name": long_name}]}));
    assert_eq!((path[0].id.as_str(), path[0].name.len()), ("a", 64));
}

/// A folder holds an open stencil when one stands in it or in a folder under it, at any depth, by its first path or a second one.
#[test]
fn a_folder_holds_an_open_stencil_at_any_depth_and_by_either_path() {
    let deep = json!([{"id": "a", "name": "A"}, {"id": "b", "name": "B"}, {"id": "c", "name": "C"}, {"id": "d", "name": "D"}]);
    let mut twice = open("twice", json!([{"id": "t", "name": "T"}]));
    twice["also_paths"] = json!([[{"id": "u", "name": "U"}, {"id": "v", "name": "V"}]]);
    let list = json!({
        "stencils": [open("deep", deep), twice],
        "available": [closed("shut", json!([{"id": "s", "name": "S"}, {"id": "s2", "name": "S2"}]), 1), closed("near", json!([{"id": "a", "name": "A"}]), 1)]
    });
    let (stencils, available) = (parse(&list), parse_available(&list));
    let tree = build(&stencils, &available);
    let holds = |f: &Folder<'_>| (f.id.to_owned(), f.holds_open);
    assert_eq!(
        tree.categories.iter().map(holds).collect::<Vec<_>>(),
        [("a".to_owned(), true), ("s".to_owned(), false), ("t".to_owned(), true), ("u".to_owned(), true)]
    );
    // Every level down to the stencil four folders deep carries it; a closed stencil beside it changes nothing.
    let mut level = &tree.categories[0];
    for id in ["b", "c", "d"] {
        level = level.folders.iter().find(|f| f.id == id).unwrap();
        assert!(level.holds_open, "{id}");
    }
    assert!(!tree.categories[1].folders[0].holds_open, "a folder of closed stencils holds none");
    assert!(tree.categories[3].folders[0].holds_open, "the second path's folder too");
    // Closed, nothing holds it.
    let shut = json!({"stencils": [], "available": [closed("deep", json!([{"id": "a", "name": "A"}, {"id": "b", "name": "B"}]), 1)]});
    let (stencils, available) = (parse(&shut), parse_available(&shut));
    let tree = build(&stencils, &available);
    assert!(!tree.categories[0].holds_open && !tree.categories[0].folders[0].holds_open);
}

/// A menu that stays open keeps the order it was made in; a stencil that opened since stays where it was, and one the order does not name comes last.
#[test]
fn a_kept_order_keeps_each_row_in_its_place_as_its_stencil_opens_or_closes() {
    let general = json!([{"id": "g", "name": "General"}]);
    let before = json!({
        "stencils": [open("one", general.clone())],
        "available": [closed("two", general.clone(), 1), closed("three", general.clone(), 1)]
    });
    let (stencils, available) = (parse(&before), parse_available(&before));
    let first = build(&stencils, &available);
    let row = |t: &Tree<'_>| t.categories[0].stencils.iter().map(|s| (s.id.to_owned(), s.open)).collect::<Vec<_>>();
    assert_eq!(row(&first), [("one".to_owned(), true), ("two".to_owned(), false), ("three".to_owned(), false)]);
    let kept: Vec<String> = first.order.iter().map(|id| (*id).to_owned()).collect();
    assert_eq!(kept, ["one", "two", "three"]);
    // Three opens and one closes: the engine lists the open ones first, the kept order does not move them.
    let after = json!({
        "stencils": [open("three", general.clone())],
        "available": [closed("one", general.clone(), 1), closed("two", general.clone(), 1), closed("four", general, 1)]
    });
    let (stencils, available) = (parse(&after), parse_available(&after));
    assert_eq!(
        row(&build(&stencils, &available)),
        [("three".to_owned(), true), ("one".to_owned(), false), ("two".to_owned(), false), ("four".to_owned(), false)]
    );
    let kept_tree = build_kept(&stencils, &available, Some(&kept));
    assert_eq!(row(&kept_tree), [("one".to_owned(), false), ("two".to_owned(), false), ("three".to_owned(), true), ("four".to_owned(), false)]);
    assert!(kept_tree.categories[0].holds_open);
    // An order that names an id twice, or ids the list does not hold, keeps the first place and lists every stencil once.
    let odd: Vec<String> = ["two", "ghost", "two", "one"].map(str::to_owned).to_vec();
    let ids: Vec<String> = build_kept(&stencils, &available, Some(&odd)).order.iter().map(|id| (*id).to_owned()).collect();
    assert_eq!(ids, ["two", "one", "three", "four"]);
}

#[test]
fn an_also_path_is_cut_at_the_depth_limit() {
    let long: Vec<Value> = (0..40).map(|i| json!({"id": format!("d{i}"), "name": format!("D{i}")})).collect();
    let paths = also_of(&json!({"also_paths": [long]}));
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].len(), MAX_DEPTH);
}
