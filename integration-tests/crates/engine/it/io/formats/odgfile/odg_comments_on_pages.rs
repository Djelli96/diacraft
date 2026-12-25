//! **The comments of a drawing with more than one page in an `.odg`**: each is written under the prefixes that its own page binds, whichever other pages have comments in the file already.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::{Dir, opened};

/// Puts a shape on the page `page` in the way `way` and gives the one to comment on; `None` for a comment on the page itself.
fn put_on(s: &mut Session, way: &str, page: u32) -> Option<u64> {
    let drop = |s: &mut Session, x: f64| {
        run(s, "shape.drop", json!({ "page": page, "stencil": "basic", "master": "rectangle", "x": x, "y": 3.0 }))["id"].as_u64().unwrap()
    };
    match way {
        "dropped" => Some(drop(s, 3.0)),
        "pasted" => {
            run(s, "edit.copy", json!({ "page": 1, "ids": [1, 2] }));
            run(s, "edit.paste", json!({ "page": page }))["ids"][0].as_u64()
        }
        "grouped" => {
            let ids = [drop(s, 3.0), drop(s, 5.0)];
            run(s, "shape.group", json!({ "page": page, "ids": ids }));
            Some(ids[1])
        }
        _ => None,
    }
}

/// The text, the page and the shape of every comment, page by page: a file holds them so, and a session in the order they were made.
fn comments_of(s: &mut Session) -> Vec<Value> {
    let list = run(s, "comment.list", json!({}))["comments"].clone();
    let mut all: Vec<Value> = list.as_array().unwrap().iter().map(|comment| json!([comment["page"], comment["text"], comment["shape"]])).collect();
    all.sort_by_key(Value::to_string);
    all
}

/// **A comment is in the file whatever page it is on and whatever pages have comments there already**: of one line and of two, on the page and on a shape that was dropped, pasted or grouped, in a new file, in a
/// save into one that holds a comment, and in one that was opened.
#[test]
fn a_comment_on_any_page_is_in_the_file_beside_those_on_others() {
    for way in ["the page", "dropped", "pasted", "grouped"] {
        for (page, other) in [(1, 2), (2, 1), (2, 2)] {
            for (at, text) in ["One line", "Two\nlines"].into_iter().enumerate() {
                for route in ["new", "saved into", "opened"] {
                    let what = format!("{way}, page {page} beside page {other}, {text:?}, {route}");
                    let dir = Dir::new();
                    let path = dir.path("a.odg");
                    let mut s = Session::isolated();
                    run(&mut s, "file.new", json!({ "units": "us" }));
                    for x in [2.0, 5.0] {
                        run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "process", "x": x, "y": 8.0 }));
                    }
                    run(&mut s, "page.add", json!({}));
                    let id = put_on(&mut s, way, page);
                    run(&mut s, "comment.add", json!({ "page": other, "text": "The first" }));
                    if route != "new" {
                        run(&mut s, "file.save_as", json!({ "path": path }));
                    }
                    if route == "opened" {
                        s = opened(&path);
                    }
                    let mut params = json!({ "page": page, "text": text });
                    if let Some(id) = id {
                        params["id"] = json!(id);
                    }
                    run(&mut s, "comment.add", params);
                    let said =
                        if route == "new" { run(&mut s, "file.save_as", json!({ "path": path })) } else { run(&mut s, "file.save", json!({})) };
                    assert_eq!(said["checked"]["classes"], json!([]), "{what}: {said}");
                    let listed = comments_of(&mut s);
                    assert_eq!(listed.len(), 2, "{what}, case {at}");
                    assert_eq!(comments_of(&mut opened(&path)), listed, "{what}");
                }
            }
        }
    }
}
