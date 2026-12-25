use diacraft_doc::{Cell, CellName, Sheet, Value};

use super::{SWITCH, of_gradient, stale_gradient};
use crate::ext::fingerprint::{Key, cell_fp};
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;

fn cells(cells: &[(&str, &str)]) -> diacraft_doc::Cells {
    let mut sheet = Sheet::default();
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    sheet.cells
}

fn carried(held: &[(&str, &str)], gone: &[&str]) -> Tier2 {
    Tier2 { cells: cells(held), gone: gone.iter().map(|name| Gone::Cell((*name).to_owned())).collect(), ..Tier2::default() }
}

fn native(switch: &str) -> Sheet {
    Sheet { cells: cells(&[("FillPattern", "1"), ("FillGradientEnabled", switch)]), ..Sheet::default() }
}

/// The data of a pattern's gradient is good while the markup names a gradient, and gives way to a plain fill.
#[test]
fn the_pattern_of_a_gradient_goes_when_the_markup_names_none() {
    let of_pattern = carried(&[("FillPattern", "28")], &["FillGradientEnabled"]);
    assert!(stale_gradient(&of_pattern, &native("1")).is_empty());
    assert_eq!(stale_gradient(&of_pattern, &native("0")), ["FillPattern", "FillGradientEnabled"]);
    assert_eq!(stale_gradient(&of_pattern, &Sheet::default()), ["FillPattern", "FillGradientEnabled"]);
    // A shape that holds the switch at 0 beside its pattern keeps the 0, which the plain fill has too.
    let mut off = carried(&[("FillPattern", "40"), ("FillGradientEnabled", "0")], &[]);
    let key = Key::Cell(SWITCH.to_owned()).attr();
    off.fps.insert(key.clone(), of_gradient());
    assert!(stale_gradient(&off, &native("1")).is_empty());
    assert_eq!(stale_gradient(&off, &native("0")), ["FillPattern"]);
    // One the save wrote beside a plain fill is no gradient's, and its pattern stays.
    for plain in [None, Some(cell_fp(SWITCH, None).text())] {
        off.fps = plain.map(|fp| (key.clone(), fp)).into_iter().collect();
        assert!(stale_gradient(&off, &native("0")).is_empty());
    }
}

/// Data that says nothing of a switch is of a shape whose fill was no gradient of another sheet: its pattern is judged by its own fingerprint.
#[test]
fn a_pattern_beside_a_plain_fill_and_a_hatch_stay() {
    assert!(stale_gradient(&carried(&[("FillPattern", "28")], &[]), &native("0")).is_empty());
    assert_eq!(stale_gradient(&carried(&[("FillPattern", "5")], &["FillGradientEnabled"]), &native("0")), ["FillGradientEnabled"]);
}

/// A switch that the shape takes from its master is said to be gone too, with the fingerprint of the markup beside it: that of a plain fill is no gradient's, and that of a gradient is.
#[test]
fn a_switch_that_a_master_turns_off_stays_gone() {
    let key = Key::Cell(SWITCH.to_owned()).attr();
    let of_master = |markup: Option<&str>| {
        let mut t = carried(&[], &["FillPattern", "FillGradientEnabled"]);
        t.fps.insert(key.clone(), cell_fp(SWITCH, markup.map(|v| Cell::constant(Value::from_text(v))).as_ref()).text());
        t
    };
    for plain in [None, Some("0")] {
        assert!(stale_gradient(&of_master(plain), &native("0")).is_empty(), "{plain:?}");
        assert!(stale_gradient(&of_master(plain), &Sheet::default()).is_empty(), "{plain:?}");
    }
    assert!(stale_gradient(&of_master(Some("1")), &native("1")).is_empty());
    assert_eq!(stale_gradient(&of_master(Some("1")), &native("0")), ["FillPattern", "FillGradientEnabled"], "another program gave it a plain fill");
}
