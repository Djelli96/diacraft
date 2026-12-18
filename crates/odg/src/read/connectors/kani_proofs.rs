//! Kani harnesses for the glue of a connector's end: the standard points named by place ([`Placed`]), the rows of a shape that lists its own points ([`own_glue_row`]), and the place of a
//! line's own point on the page ([`Place::page_share`] in the box of the line's two ends, [`Boxed::Line`]).

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

/// [`Placed::id`] and [`Placed::row`], for **every** row, every id and each of the eight flag sets: each undoes the other, so an end comes back on the row it was glued to; a standard row has a
/// standard id, and any other row is its own id.
#[kani::proof]
fn a_row_named_by_its_place_is_read_back_as_the_same_row() {
    let placed = Placed { beside: kani::any(), across: (kani::any(), kani::any()) };
    let (row, id): (u32, u32) = (kani::any(), kani::any());
    let named = placed.id(row);
    assert!(placed.row(named) == row);
    assert!(placed.id(placed.row(id)) == id);
    assert!((named < 4) == (row < 4));
    if row >= 4 {
        assert!(named == row);
    }
    kani::cover!(!placed.beside & placed.across.0 & (row == 1) & (named == 1), "the left side mirrored across is the right side's point");
    kani::cover!(placed.beside & placed.across.1 & (row == 0) & (named == 2), "the top mirrored down is the bottom's point");
    kani::cover!(row == u32::MAX, "the last row");
}

/// The rows a writer lists as a shape's own points are at most 4,096 (`write::geometry::MOST_GLUE_POINTS`). For **every** one of them the id written, the row four on, is below the ids the reader
/// takes ([`MOST_ID`]) and reads back as the row.
#[kani::proof]
fn every_row_a_writer_lists_has_an_id_the_reader_takes_and_reads_back() {
    let row: u32 = kani::any();
    kani::assume(row < 4096);
    let id = row + 4;
    assert!((id as usize) < MOST_ID);
    assert!(own_glue_row(id) == Some(row));
    kani::cover!(row == 4095, "the last row listed");
}

/// The sine and the cosine of the turn under proof, as bits: [`set_turn`] writes them and [`turn`] reads them.
static TURN: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

/// Makes `sin` and `cos` the turn [`turn`] gives.
fn set_turn(sin: f64, cos: f64) {
    TURN[0].store(sin.to_bits(), Ordering::Relaxed);
    TURN[1].store(cos.to_bits(), Ordering::Relaxed);
}

/// In place of [`Place::sin_cos`], whose sine and cosine Kani gives as any two numbers from -1 to 1 (and not the same two at each call): the turn the harness chose.
fn turn(_: &Place) -> (f64, f64) {
    (f64::from_bits(TURN[0].load(Ordering::Relaxed)), f64::from_bits(TURN[1].load(Ordering::Relaxed)))
}

/// A sine or a cosine as [`Place::sin_cos`] can give it: 0, or a number from -1 to 1 that is not within twelve places of 0.
fn any_share_of_a_turn() -> f64 {
    let v: f64 = kani::any();
    kani::assume(v == 0.0 || (v.abs() >= 1.0e-12 && v.abs() <= 1.0));
    v
}

/// A line of the length `w` as its place on the page: its box is that of its two ends.
fn a_line() -> Place {
    Place { angle: 0.0, flip: (kani::any(), kani::any()), boxed: Boxed::Line }
}

/// [`Place::page_share`] of a line, for **every** turn and mirror, every finite length above 0 and every point from its begin to its end: there is a place, and its share is 0 along an axis the
/// line has no length on.
#[kani::proof]
#[kani::stub(crate::read::connectors::Place::sin_cos, turn)]
fn a_point_of_a_line_has_a_place_on_the_page_at_every_turn() {
    let (sin, cos) = (any_share_of_a_turn(), any_share_of_a_turn());
    set_turn(sin, cos);
    let (w, x): (f64, f64) = (kani::any(), kani::any());
    kani::assume(w.is_finite() && w > 0.0 && x >= 0.0 && x <= w);
    let got = a_line().page_share((x, 0.0), (w, 0.0));
    assert!(got.is_some());
    if let Some((across, down)) = got {
        assert!(cos != 0.0 || across == 0.0);
        assert!(sin != 0.0 || down == 0.0);
    }
    kani::cover!((cos == 0.0) & (sin == 1.0), "an upright line");
    kani::cover!((cos != 0.0) & (sin != 0.0), "a slanted line");
}

/// [`Place::page_share`] of a line that is level or upright on the page, `$w` inches long, for every mirror and **every** point from its begin to its end: the share along the line is from -0.5 to
/// 0.5, exactly a half at either end, and 0 across it. `$sin` and `$cos` are the turn's, which a quarter turn has exactly. One harness for each turn and length.
macro_rules! a_point_of_a_quarter_turned_line {
    ($($name:ident: $sin:literal, $cos:literal, $w:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::stub(crate::read::connectors::Place::sin_cos, turn)]
            fn $name() {
                set_turn($sin, $cos);
                let x: f64 = kani::any();
                kani::assume(x >= 0.0 && x <= $w);
                let got = a_line().page_share((x, 0.0), ($w, 0.0));
                assert!(got.is_some());
                if let Some((across, down)) = got {
                    let (along, beside) = if $sin == 0.0 { (across, down) } else { (down, across) };
                    assert!(along >= -0.5 && along <= 0.5);
                    assert!(beside == 0.0);
                    if x == 0.0 || x == $w {
                        assert!(along.abs() == 0.5);
                    }
                    kani::cover!(along == 0.0, "the middle of the line");
                    kani::cover!((along > 0.0) & (along < 0.5), "a point inside the line");
                }
            }
        )*
    };
}

a_point_of_a_quarter_turned_line! {
    a_point_of_a_level_line_is_within_half_the_box_of_its_middle: 0.0, 1.0, 3.0,
    a_point_of_an_upright_line_is_within_half_the_box_of_its_middle: 1.0, 0.0, 0.7,
    a_point_of_a_line_turned_half_round_is_within_half_the_box_of_its_middle: 0.0, -1.0, 1000.1,
    a_point_of_a_line_turned_three_quarters_is_within_half_the_box_of_its_middle: -1.0, 0.0, 0.0001,
}

/// [`Place::page_share`] of a line that is level or upright on the page, for every mirror, **every** length from a normal number up and every point from its begin to its end: the share along the
/// line is from -0.5 to 0.5. `$sin` and `$cos` are the turn's, which a quarter turn has exactly. (That either end is exactly a half is held at the lengths above: at every length it ran past the
/// solver's time.)
macro_rules! a_point_of_a_quarter_turned_line_of_any_length {
    ($($name:ident: $sin:literal, $cos:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::solver(kissat)]
            #[kani::stub(crate::read::connectors::Place::sin_cos, turn)]
            fn $name() {
                set_turn($sin, $cos);
                let (w, x): (f64, f64) = (kani::any(), kani::any());
                kani::assume(w.is_finite() && w >= 2.0 * f64::MIN_POSITIVE && x >= 0.0 && x <= w);
                let got = a_line().page_share((x, 0.0), (w, 0.0)).map(|(across, down)| if $sin == 0.0 { across } else { down });
                assert!(got.is_some_and(|along| along >= -0.5 && along <= 0.5));
            }
        )*
    };
}

a_point_of_a_quarter_turned_line_of_any_length! {
    a_point_of_a_level_line_of_any_length_is_within_half_the_box_of_its_middle: 0.0, 1.0,
    a_point_of_an_upright_line_of_any_length_is_within_half_the_box_of_its_middle: 1.0, 0.0,
    a_point_of_a_line_of_any_length_turned_half_round_is_within_half_the_box_of_its_middle: 0.0, -1.0,
    a_point_of_a_line_of_any_length_turned_three_quarters_is_within_half_the_box_of_its_middle: -1.0, 0.0,
}

/// [`Place::page_share`] of a slanted line `$w` inches long, for every mirror and **every** point from its begin to its end: both shares are from -0.5 to 0.5, exactly a half at either end. One
/// harness for each turn and length.
macro_rules! a_point_of_a_slanted_line {
    ($($name:ident: $sin:literal, $cos:literal, $w:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::stub(crate::read::connectors::Place::sin_cos, turn)]
            fn $name() {
                set_turn($sin, $cos);
                let x: f64 = kani::any();
                kani::assume(x >= 0.0 && x <= $w);
                let got = a_line().page_share((x, 0.0), ($w, 0.0));
                assert!(got.is_some());
                if let Some((across, down)) = got {
                    assert!(across >= -0.5 && across <= 0.5 && down >= -0.5 && down <= 0.5);
                    if x == 0.0 || x == $w {
                        assert!(across.abs() == 0.5 && down.abs() == 0.5);
                    }
                    kani::cover!((across == 0.0) & (down == 0.0), "the middle of the line");
                    kani::cover!((across > 0.0) & (across < 0.5), "a point inside the line");
                }
            }
        )*
    };
}

a_point_of_a_slanted_line! {
    a_point_of_a_line_at_thirty_degrees_is_within_half_the_box_of_its_middle: 0.49999999999999994, 0.8660254037844387, 3.0,
    a_point_of_a_line_at_a_hundred_and_thirty_five_degrees_is_within_half_the_box_of_its_middle: 0.7071067811865476, -0.7071067811865475, 0.7,
}
