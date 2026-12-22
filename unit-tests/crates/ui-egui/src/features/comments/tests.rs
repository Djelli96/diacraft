use super::*;

fn row(id: u32, page: u32, anchor: (f64, f64)) -> Row {
    Row {
        id,
        parent: None,
        page,
        shape: Some(1),
        author: "A".to_owned(),
        initials: "A".to_owned(),
        text: "t".to_owned(),
        date: String::new(),
        edited: false,
        done: false,
        anchor,
        head: None,
        gone: false,
    }
}

fn area() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 800.0))
}

#[test]
fn a_comment_is_said_to_be_edited_only_when_its_edit_date_is_not_its_date() {
    // A comment never edited has its date as its edit date.
    let edited = |edit: Value| row_of(&json!({"id": 1, "page": 1, "date": "2031-03-07T10:00:00Z", "edit_date": edit})).unwrap().edited;
    assert!(!edited(Value::Null));
    assert!(!edited(json!("2031-03-07T10:00:00Z")));
    assert!(edited(json!("2031-03-07T10:00:01Z")));
}

/// 96 points to the inch, from the page's lower left at the area's lower left.
fn screen(p: (f64, f64)) -> Pos2 {
    pos2((p.0 * 96.0) as f32, (800.0 - p.1 * 96.0) as f32)
}

#[test]
fn a_hundred_thousand_comments_on_one_anchor_are_one_stack_of_markers_found_by_a_pass() {
    let rows: Vec<Row> = (1..=100_000).map(|i| row(i, 1, (3.0, 4.0))).collect();
    crate::work::reset();
    let placed = places(&rows, 1, area(), screen);
    assert_eq!(placed.len(), MAX_STACK, "one stack of markers");
    assert_eq!(placed.last().map(|p| p.more), Some(100_000 - MAX_STACK), "the others are counted on the last");
    let work = crate::work::work();
    assert_eq!(work.comment_rows_seen, 100_000, "each row is looked at once");
    assert!(work.comment_cells_probed <= 2 * 100_000, "at most two probes of the table for each: {}", work.comment_cells_probed);
    // The same rows spread over the page cost the same looks: the count is the yardstick.
    let spread: Vec<Row> = (1..=100_000).map(|i| row(i, 1, (f64::from(i % 10), f64::from(i % 8)))).collect();
    crate::work::reset();
    let _ = places(&spread, 1, area(), screen);
    assert_eq!(crate::work::work().comment_rows_seen, 100_000);
}

#[test]
fn markers_stack_one_under_another_and_each_is_at_most_the_cap() {
    let rows: Vec<Row> = (1..=2).map(|i| row(i, 1, (3.0, 4.0))).collect();
    let placed = places(&rows, 1, area(), screen);
    assert_eq!(placed.len(), 2);
    assert!((placed[1].at.y - placed[0].at.y - MARKER).abs() < 1e-3, "the second is a marker's height lower");
    assert_eq!(placed[0].more + placed[1].more, 0);
}

#[test]
fn an_anchor_that_is_not_a_number_or_is_nowhere_near_the_page_has_no_marker_and_the_frame_ends() {
    let rows = vec![
        row(1, 1, (1e30, 1e30)),
        row(2, 1, (f64::NAN, 1.0)),
        row(3, 1, (f64::INFINITY, -f64::INFINITY)),
        row(4, 1, (-1e30, 2.0)),
        row(5, 1, (2.0, 2.0)),
        row(6, 2, (2.0, 2.0)),
    ];
    let placed = places(&rows, 1, area(), |p| pos2(p.0 as f32 * 96.0, 800.0 - p.1 as f32 * 96.0));
    assert_eq!(placed.iter().map(|p| p.row.id).collect::<Vec<_>>(), vec![5], "only the marker that is on the area, of this page");
}

#[test]
fn at_most_the_cap_of_markers_a_frame() {
    let rows: Vec<Row> = (0..5_000).map(|i| row(i + 1, 1, (f64::from(i % 10) * 0.5, f64::from(i / 10 % 8) * 0.5))).collect();
    assert!(places(&rows, 1, area(), screen).len() <= MAX_MARKERS);
}
