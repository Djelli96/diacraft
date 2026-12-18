use super::*;

fn grid(rows: u32, columns: u32, between: Between) -> ArrayGrid {
    ArrayGrid { rows, columns, row_spacing: 1.0, column_spacing: 1.0, between, match_rotation: false }
}

#[test]
fn the_copies_are_every_place_but_the_first_within_what_one_paste_makes() {
    assert_eq!(grid(2, 3, Between::Centers).copies(1).unwrap(), 5);
    assert_eq!(grid(1, 2, Between::Centers).copies(0).unwrap(), 1, "a copy of nothing is counted as one");
    assert_eq!(grid(1, 1, Between::Centers).copies(1).unwrap(), 0);
    assert_eq!(grid(1, u32::try_from(MAX_COPY_SHAPES).unwrap() + 1, Between::Centers).copies(1).unwrap(), MAX_COPY_SHAPES);
    assert!(grid(1, u32::try_from(MAX_COPY_SHAPES).unwrap() + 2, Between::Centers).copies(1).is_err());
    assert!(grid(2, 2, Between::Centers).copies(MAX_COPY_SHAPES).is_err(), "three copies of a full paste");
    assert!(grid(u32::MAX, u32::MAX, Between::Centers).copies(1).is_err(), "no overflow");
    assert!(grid(u32::MAX, u32::MAX, Between::Centers).copies(usize::MAX).is_err(), "no overflow");
}

#[test]
fn a_step_is_the_spacing_between_centres_and_adds_the_size_between_edges() {
    let centres = grid(2, 2, Between::Centers);
    assert_eq!(centres.step(1.5, 2.0, 2, "row").unwrap(), 1.5);
    assert_eq!(centres.step(-1.5, 2.0, 2, "row").unwrap(), -1.5);
    let edges = grid(2, 2, Between::Edges);
    assert_eq!(edges.step(1.5, 2.0, 2, "row").unwrap(), 3.5);
    assert_eq!(edges.step(-1.5, 2.0, 2, "row").unwrap(), -3.5);
    assert_eq!(edges.step(0.0, 2.0, 2, "row").unwrap(), 2.0, "the shapes touch");
    assert_eq!(edges.step(-0.0, 2.0, 2, "row").unwrap(), 2.0, "a zero without a sign goes right and up");
}

#[test]
fn a_step_of_nothing_is_refused_only_where_there_is_more_than_one_place() {
    let centres = grid(2, 2, Between::Centers);
    assert!(centres.step(0.0, 2.0, 2, "row").is_err());
    assert!(centres.step(1.0e-12, 2.0, 2, "row").is_err());
    assert_eq!(centres.step(0.0, 2.0, 1, "row").unwrap(), 0.0);
    // A line has no height: between edges at 0 the copies would lie on it.
    assert!(grid(2, 1, Between::Edges).step(0.0, 0.0, 2, "row").is_err());
}

#[test]
fn a_far_place_past_the_coordinate_limit_is_refused() {
    let bounds = Rect { x0: 0.0, y0: 0.0, x1: 1.0, y1: 1.0 };
    assert!(within_page(&bounds, &[(0.0, 0.0), (MAX_COORD - 1.0, 0.0)]).is_ok());
    for far in [(MAX_COORD, 0.0), (0.0, -MAX_COORD - 2.0), (f64::INFINITY, 0.0), (0.0, f64::NAN)] {
        assert!(within_page(&bounds, &[far]).is_err(), "{far:?}");
    }
}

#[test]
fn a_grid_with_no_rows_or_columns_makes_nothing_and_never_panics() {
    let mut doc = diacraft_doc::Document::new_blank();
    let rectangle = crate::stencil::find_master("rectangle").unwrap();
    let id = crate::draw::drop_shape(&mut doc, 1, rectangle, 2.0, 2.0).unwrap().id;
    for (rows, columns) in [(0, 0), (0, 3), (3, 0), (1, 1)] {
        assert!(grid(rows, columns, Between::Edges).places(&doc, 1, &[id], 1).unwrap().is_empty(), "{rows} x {columns}");
    }
}
