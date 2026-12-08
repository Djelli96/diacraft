//! The comments on a group the writer writes anew stay on it, with their replies, their authors, their dates and their Done marks.

use super::*;

/// What each comment of the drawing says: who wrote it and when, its edit date and Done mark, its text and the text it answers, and the shape it is on, by the shape's place among the
/// page's top-level shapes (an `.odg` read again numbers the shapes anew).
fn said_of_comments(s: &mut Session) -> Vec<String> {
    let page = page_id(s, 0);
    let listed = run(s, "comment.list", json!({ "page": page }));
    let list = listed["comments"].as_array().unwrap();
    let doc = s.document().unwrap();
    let places: Vec<u32> = doc.pages.get(0).unwrap().shapes.iter().map(|x| x.id).collect();
    let mut out: Vec<String> = list
        .iter()
        .map(|c| {
            let on = c["shape"].as_u64().map(|id| places.iter().position(|p| u64::from(*p) == id));
            let to = c["parent"].as_u64().and_then(|p| list.iter().find(|o| o["id"].as_u64() == Some(p))).map(|o| o["text"].clone());
            format!("{} {} {} {} done={} {} answers={to:?} on={on:?}", c["author"], c["initials"], c["date"], c["edit_date"], c["done"], c["text"])
        })
        .collect();
    out.sort();
    out
}

/// Two comments on the shape `id`, the first answered, the second marked done, by a person with a name.
fn commented(s: &mut Session, id: u32) {
    let page = page_id(s, 0);
    run(s, "comment.author", json!({ "name": "Ada Lovelace", "initials": "AL" }));
    let first = run(s, "comment.add", json!({ "id": id, "page": page, "text": "Is this the latest?" }))["comment"]["id"].clone();
    run(s, "comment.reply", json!({ "comment": first, "text": "It is, as of today." }));
    let second =
        u32::try_from(run(s, "comment.add", json!({ "id": id, "page": page, "text": "Check the figures" }))["comment"]["id"].as_u64().unwrap())
            .unwrap();
    s.edit("Test a Done mark", |doc: &mut Document| {
        doc.comments.set_done(second, true, std::sync::Arc::from("2031-04-01T00:00:00Z")).unwrap();
        Ok(())
    })
    .unwrap();
}

/// The comments the session `s` holds, then `file.save` and the file read again: the same comments, each on the same shape.
fn kept(faults: &mut Vec<String>, s: &mut Session, path: &str, what: &str) {
    let held = said_of_comments(s);
    assert_eq!(held.len(), 3, "{what}: {held:?}");
    assert!(held.iter().all(|c| c.contains("on=Some(Some(")), "{what}: each comment is on a shape: {held:?}");
    if let Err(e) = s.execute("file.save", &json!({})) {
        faults.push(format!("{what}: {e}"));
        return;
    }
    let read = said_of_comments(&mut opened(path));
    if read != held {
        faults.push(format!("{what}: the file read again says\n    {}\n  and the session\n    {}", read.join("\n    "), held.join("\n    ")));
    }
}

/// The Planting Key, which a variety makes again: its comments are on it after Save and a reopen, in the session that saved the `.odg` and after a reopen.
#[test]
fn the_comments_on_the_planting_key_stay_on_it_when_it_is_made_again() {
    let mut faults = Vec::new();
    for reopen in [true, false] {
        let what = if reopen { "after a reopen" } else { "in the session that saved it" };
        let Garden { mut s, key, .. } = garden();
        commented(&mut s, key);
        let dir = Dir::new();
        let path = dir.path("garden.odg");
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = if reopen { opened(&path) } else { s };
        drop_crop(&mut again, "Beet", (7.5, 2.0));
        kept(&mut faults, &mut again, &path, what);
    }
    assert_no_faults(&faults);
}

/// An organisation chart's position, which a change of family makes again: its comments are on it after Save and a reopen, in the session that made the `.odg` and after a reopen.
#[test]
fn the_comments_on_a_position_stay_on_it_when_the_family_changes() {
    let mut faults = Vec::new();
    for reopen in [true, false] {
        let what = if reopen { "a family changed after a reopen" } else { "a family changed in the session that saved it" };
        let mut s = pinned();
        run(&mut s, "file.new", json!({}));
        two_positions(&mut s);
        let position = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
        commented(&mut s, position);
        let dir = Dir::new();
        let path = dir.path("chart.odg");
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = if reopen { opened(&path) } else { s };
        run(&mut again, "orgchart.change_family", json!({ "family": "shaded", "layout": false }));
        kept(&mut faults, &mut again, &path, what);
    }
    assert_no_faults(&faults);
}
