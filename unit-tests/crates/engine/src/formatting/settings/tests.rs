use super::*;
use crate::Session;
use crate::formatting::look_of;
use serde_json::{Value, json};
use std::sync::Arc;

fn chars(s: &str) -> TextPart {
    TextPart::Chars(Arc::from(s))
}

#[test]
fn the_rows_at_a_character_are_the_markers_before_it() {
    let parts = vec![TextPart::Cp(0), TextPart::Pp(0), chars("He"), TextPart::Cp(1), chars("ll"), TextPart::Tp(2), TextPart::Cp(0), chars("o")];
    assert_eq!(rows_at(&parts, 0), (0, 0, 0));
    assert_eq!(rows_at(&parts, 1), (0, 0, 0));
    assert_eq!(rows_at(&parts, 2), (1, 0, 0));
    assert_eq!(rows_at(&parts, 4), (0, 0, 2));
    assert_eq!(rows_at(&parts, 99), (0, 0, 2), "past the end: the last markers");
    assert_eq!(rows_at(&[], 0), (0, 0, 0));
}

#[test]
fn line_spacing_and_bullet_size_read_back_what_they_write() {
    for spacing in [LineSpacing::Percent(120.0), LineSpacing::Points(14.0)] {
        let back = LineSpacing::from_cell(spacing.cell());
        match (spacing, back) {
            (LineSpacing::Percent(a), LineSpacing::Percent(b)) | (LineSpacing::Points(a), LineSpacing::Points(b)) => {
                assert!((a - b).abs() < 1e-9)
            }
            _ => panic!("{spacing:?} read back as {back:?}"),
        }
    }
    assert_eq!(LineSpacing::from_cell(0.0), LineSpacing::Percent(100.0), "0 is one size's height");
    assert_eq!(BulletSize::from_cell(-1.0), BulletSize::Percent(100.0));
    assert_eq!(BulletSize::from_cell(0.0), BulletSize::Percent(100.0), "0 is the size of the text");
    assert!(LineSpacing::Percent(0.0).check().is_err() && LineSpacing::Points(f64::NAN).check().is_err());
    assert!(BulletSize::Percent(1001.0).check().is_err() && BulletSize::Points(12.0).check().is_ok());
}

#[test]
fn a_size_out_of_range_is_refused_by_the_name_of_its_parameter() {
    let words = |line, bullet| check_shares(line, bullet).unwrap_err().message;
    assert_eq!(words(Some(LineSpacing::Percent(0.0)), None), "`line_spacing` must be more than 0 and at most 1000 percent");
    assert_eq!(words(Some(LineSpacing::Points(7201.0)), None), "`line_height` must be more than 0 and at most 7200 points");
    assert_eq!(words(None, Some(BulletSize::Percent(f64::INFINITY))), "`bullet_size` must be more than 0 and at most 1000 percent");
    assert_eq!(words(None, Some(BulletSize::Points(-1.0))), "`bullet_points` must be more than 0 and at most 7200 points");
    assert!(check_shares(Some(LineSpacing::Points(7200.0)), Some(BulletSize::Percent(1000.0))).is_ok());
}

#[test]
fn stops_are_sorted_and_a_place_twice_or_past_sixty_is_refused() {
    let stop = |position: f64| TabStop { position, align: TabAlign::Left };
    let sorted = sorted_stops("tabs", &[stop(3.0), stop(1.0)]).unwrap();
    assert_eq!(sorted.iter().map(|s| s.position).collect::<Vec<_>>(), [1.0, 3.0]);
    assert!(sorted_stops("tabs", &[stop(1.0), stop(1.0)]).is_err());
    assert!(sorted_stops("tabs", &[stop(-0.5)]).is_err());
    assert!(sorted_stops("tabs", &[stop(f64::INFINITY)]).is_err());
    let many: Vec<TabStop> = (0..61).map(|n| stop(f64::from(n) * 0.1)).collect();
    assert!(sorted_stops("tabs", &many).is_err());
    assert!(sorted_stops("tabs", &many[..60]).is_ok());
}

#[test]
fn position_and_tab_alignment_words_and_cells_agree() {
    for p in [Position::Normal, Position::Superscript, Position::Subscript] {
        assert_eq!(Position::from_word(p.word()), Some(p));
        assert_eq!(Position::from_cell(f64::from(p.cell())), p);
    }
    for a in TabAlign::ALL {
        assert_eq!(TabAlign::from_word(a.word()), Some(a));
        assert_eq!(TabAlign::from_cell(f64::from(a.cell())), a);
    }
    assert_eq!(TabAlign::from_cell(4.0), TabAlign::Decimal, "4 and above read as decimal");
    assert_eq!(Position::from_cell(f64::NAN), Position::Normal);
}

/// Runs a command that must succeed.
fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn shapes_with_and_without_a_master_and_a_group_are_each_read_by_their_own_cells() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({}));
    let drop = |s: &mut Session, x: f64| id_of(&run(s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": x, "y": 2.0 })));
    let draw =
        |s: &mut Session, x: f64| id_of(&run(s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[x, 4.0], [x + 1.0, 5.0]] })));
    let (dropped, drawn, member, other) = (drop(&mut s, 2.0), draw(&mut s, 4.0), drop(&mut s, 6.0), draw(&mut s, 6.0));
    for id in [dropped, drawn, member, other] {
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "x" }));
    }
    let group = id_of(&run(&mut s, "shape.group", json!({ "ids": [member, other] })));
    run(&mut s, "text.format", json!({ "ids": [dropped], "size": 14, "language": "fr-fr", "line_spacing": 150 }));
    run(&mut s, "text.format", json!({ "ids": [drawn], "size": 18, "language": "de-de", "line_height": 20 }));
    run(&mut s, "text.format", json!({ "ids": [member, other], "size": 9, "language": "es-es", "line_spacing": 130 }));
    let doc = s.document().unwrap();
    let asked = [dropped, drawn, group, member];
    let settings = text_settings(doc, 1, &asked, None).unwrap();
    let read: Vec<(&str, bool, f64)> = settings
        .iter()
        .map(|t| match t.line {
            LineSpacing::Percent(p) => (t.language.as_str(), true, p.round()),
            LineSpacing::Points(q) => (t.language.as_str(), false, q.round()),
        })
        .collect();
    assert_eq!(read, [("fr-FR", true, 150.0), ("de-DE", false, 20.0), ("es-ES", true, 130.0), ("es-ES", true, 130.0)]);
    let sizes: Vec<f64> = look_of(doc, 1, &asked).unwrap().iter().map(|l| l.size.round()).collect();
    assert_eq!(sizes, [14.0, 18.0, 9.0, 9.0]);
}
