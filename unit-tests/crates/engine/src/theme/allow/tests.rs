use crate::Session;
use diacraft_doc::{Owner, ShapeRef};
use serde_json::{Value, json};

/// Runs a command that must succeed.
fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn shape_at(s: &Session, id: u32) -> ShapeRef {
    s.document().unwrap().find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"))
}

/// Writes `formula` in the cell `cell` of the master the shape `id` came from.
fn set_on_master(s: &mut Session, id: u32, cell: &str, formula: &str) {
    let doc = s.document().unwrap();
    let master = doc.shape(&shape_at(s, id)).unwrap().master.unwrap();
    let shape = doc.masters.iter().find(|m| m.id == master).unwrap().shapes.get(0).unwrap().id;
    run(s, "sheet.set_cell", json!({ "master": master, "id": shape, "cell": cell, "formula": formula }));
}

/// The value the shape holds itself in `cell`, if it holds the cell.
fn own(s: &Session, id: u32, cell: &str) -> Option<String> {
    let doc = s.document().unwrap();
    doc.shape(&shape_at(s, id)).unwrap().sheet.cell(cell).map(|c| c.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default())
}

#[test]
fn ticking_allow_themes_answers_for_each_shape_of_a_mix_by_the_locks_its_master_gives_it() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    let drop = |s: &mut Session, master: &str, x: f64| id_of(&run(s, "shape.drop", json!({ "master": master, "page": 1, "x": x, "y": 2.0 })));
    let draw =
        |s: &mut Session, x: f64| id_of(&run(s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[x, 4.0], [x + 0.5, 5.0]] })));
    let (first, second) = (drop(&mut s, "rectangle", 1.0), drop(&mut s, "rectangle", 2.0));
    let other = drop(&mut s, "ellipse", 3.0);
    let guarded = drop(&mut s, "diamond", 4.0);
    let drawn = draw(&mut s, 1.0);
    let members = [draw(&mut s, 3.0), draw(&mut s, 4.0)];
    let group = id_of(&run(&mut s, "shape.group", json!({ "ids": members })));
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    set_on_master(&mut s, first, "LockThemeColors", "1");
    set_on_master(&mut s, other, "LockThemeFonts", "1");
    set_on_master(&mut s, other, "LockThemeEffects", "1");
    set_on_master(&mut s, guarded, "LockThemeIndex", "GUARD(1)");
    run(&mut s, "shape.allow_themes", json!({ "ids": [first, drawn, group], "page": 1, "allow": false }));

    let all = [first, second, other, drawn, group, guarded];
    let answer = run(&mut s, "shape.allow_themes", json!({ "ids": all, "page": 1, "allow": true }));
    assert_eq!(answer["changed"], 5, "the guarded one is not changed: {answer}");
    assert_eq!(answer["kept"], json!([guarded]), "{answer}");
    for id in [first, second] {
        assert_eq!(own(&s, id, "LockThemeColors").as_deref(), Some("0"), "shape {id} answers its master's lock");
        assert_eq!(own(&s, id, "LockThemeFonts"), None, "shape {id}");
    }
    assert_eq!(own(&s, other, "LockThemeFonts").as_deref(), Some("0"));
    assert_eq!(own(&s, other, "LockThemeEffects").as_deref(), Some("0"));
    assert_eq!(own(&s, other, "LockThemeColors"), None);
    assert_eq!(own(&s, drawn, "LockThemeColors"), None, "its own cells are taken away");
    assert_eq!(own(&s, group, "LockThemeColors"), None, "its own cells are taken away");
}
