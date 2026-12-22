//! Where an item of a data graphic stands against its shape: the formulas of the pins of the member that draws it, which read the shape's
//! size, so that the item follows the shape when it is sized (a move and a turn are the group's).
//!
//! Our rule: the specification says nothing of two items at one place. Items at the same place stand one under another in their order, the first on top, and the whole stack takes
//! the place as one box: a stack of one item is exactly.
//!
//! A Callout Offset of Left or Right moves its item 1/8 in that way from the place on a drawing in US units, and 3 mm on a metric one (`settings::offset_amount`), on
//! whichever side of the shape the place is. A Heading's Horizontal Offset does the same, and its Vertical Offset moves it that far up or down.

use std::collections::BTreeSet;

use super::definition::{Horizontal, Position, Vertical};
use super::saved::GAP_ROW;
use crate::stencil::number_text;

pub(super) struct Gap {
    pub length: f64,
    pub per_inch: f64,
}
    #[cfg(any(test, kani))]
    pub(super) const NONE: Gap = Gap { length: 0.0, per_inch: 1.0 };
}
pub(super) fn across(h: Horizontal) -> (f64, f64) {
pub(super) fn up(v: Vertical) -> (f64, f64) {
pub(super) struct Boxed {
pub(super) type Written = (String, f64);
pub(super) fn pins(host: u32, shape: (f64, f64), position: Position, stack: &[Boxed], index: usize, gap: &Gap) -> Option<(Written, Written)> {
pub(super) fn own_across(shape: &str, now: (f64, f64), h: Horizontal, offset: f64, gap: &Gap) -> Written {
pub(super) fn own_up(shape: &str, now: (f64, f64), v: Vertical, lift: f64, gap: &Gap) -> Written {

/// What a cell of a pin's formula is, as far as the list of an own place goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Refers {
    /// The width (across) or height (up) of the shape the item is placed against.
    Shape,
    /// The item's own width or height.
    Own,
    /// The page's `User.msvDGCalloutGap`.
    Gap,
    /// Any other cell, of this shape or another.
    Other,
}

/// Which way a pin runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    Across,
    Up,
}

impl Axis {
    fn cell(self) -> &'static str {
        match self {
            Axis::Across => "width",
            Axis::Up => "height",
        }
    }
}

/// The cells the `formula` of a pin refers to: the shape `shape`'s width or height, the item's own, the page's gap row, and any other. Numbers, functions and the unit `in` are no cells.
pub(super) fn refers_of(formula: &str, shape: u32, axis: Axis) -> BTreeSet<Refers> {
    let mut found = BTreeSet::new();
    let text: Vec<char> = formula.chars().collect();
    let mut at = 0_usize;
    while at < text.len() {
        let mut end = at;
        while text.get(end).is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '!')) {
            end += 1;
        }
        if end == at {
            at += 1;
            continue;
        }
        let word: String = text.get(at..end).unwrap_or_default().iter().collect::<String>().to_lowercase();
        let call = text.get(end..).is_some_and(|rest| rest.iter().find(|c| !c.is_whitespace()) == Some(&'('));
        at = end;
        if word.starts_with(|c: char| c.is_ascii_digit() || c == '.') || call || word == "in" {
            continue;
        }
        let cell = axis.cell();
        let shape_cell = format!("sheet.{shape}!{cell}");
        found.insert(if word == cell {
            Refers::Own
        } else if word == shape_cell {
            Refers::Shape
        } else if word == format!("thepage!user.{}", GAP_ROW.to_lowercase()) {
            Refers::Gap
        } else {
            Refers::Other
        });
    }
    found
}

/// The cells a pin across of an item at the own place `h` refers to.
pub(super) fn across_refers(h: Horizontal) -> BTreeSet<Refers> {
    match h {
        Horizontal::FarLeft => BTreeSet::from([Refers::Own, Refers::Gap]),
        Horizontal::LeftEdge => BTreeSet::new(),
        Horizontal::Left => BTreeSet::from([Refers::Own]),
        Horizontal::Center | Horizontal::RightEdge => BTreeSet::from([Refers::Shape]),
        Horizontal::Right => BTreeSet::from([Refers::Shape, Refers::Own]),
        Horizontal::FarRight => BTreeSet::from([Refers::Shape, Refers::Own, Refers::Gap]),
    }
}

/// The cells a pin up of an item at the own place `v` refers to.
pub(super) fn up_refers(v: Vertical) -> BTreeSet<Refers> {
    match v {
        Vertical::Below => BTreeSet::from([Refers::Own, Refers::Gap]),
        Vertical::BottomEdge => BTreeSet::new(),
        Vertical::Bottom => BTreeSet::from([Refers::Own]),
        Vertical::Middle | Vertical::TopEdge => BTreeSet::from([Refers::Shape]),
        Vertical::Top => BTreeSet::from([Refers::Shape, Refers::Own]),
        Vertical::Above => BTreeSet::from([Refers::Shape, Refers::Own, Refers::Gap]),
    }
}

/// A formula as DiaCraft compares formulas: in capitals and without spaces.
pub(super) fn squeezed(source: &str) -> String {
    source.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_uppercase()
}

/// Whether a pin across (`squeezed`) is DiaCraft's own form, which refers to both sizes at every place: `Sheet.<shape>!Width*…+Width*…`. The reference's form of an own place is read by the
/// cells it refers to, and this form, which says none of them, by the values.
pub(super) fn in_diacraft_form_across(squeezed: &str, shape: u32) -> bool {
    squeezed.starts_with(&format!("SHEET.{shape}!WIDTH*")) && squeezed.contains("+WIDTH*")
}

/// Whether a pin up (`squeezed`) is DiaCraft's own form: `Sheet.<shape>!Height*…`, ending where every one of ours ends.
pub(super) fn in_diacraft_form_up(squeezed: &str, shape: u32) -> bool {
    squeezed.starts_with(&format!("SHEET.{shape}!HEIGHT*")) && squeezed.ends_with("-HEIGHT*0.5")
}

/// Whether a pin across is one DiaCraft writes for an item at `h` standing against the shape `shape`: its own form, the form of the reference's own place, or a number at Left Edge (0, or moved by
/// a Callout Offset of `step` drawing units either way). A pin that is none was set by a person or a file.
pub(super) fn ours_across(formula: Option<&str>, value: f64, shape: u32, h: Horizontal, step: f64) -> bool {
    match formula {
        Some(text) => {
            in_diacraft_form_across(&squeezed(text), shape)
                || (!across_refers(h).is_empty() && refers_of(text, shape, Axis::Across) == across_refers(h))
        }
        None => h == Horizontal::LeftEdge && [0.0, step, -step].iter().any(|n| (value - n).abs() < 1.0e-6),
    }
}

/// [`ours_across`] for a pin up; `step` is a Heading's Vertical Offset.
pub(super) fn ours_up(formula: Option<&str>, value: f64, shape: u32, v: Vertical, step: f64) -> bool {
    match formula {
        Some(text) => in_diacraft_form_up(&squeezed(text), shape) || (!up_refers(v).is_empty() && refers_of(text, shape, Axis::Up) == up_refers(v)),
        None => v == Vertical::BottomEdge && [0.0, step, -step].iter().any(|n| (value - n).abs() < 1.0e-6),
    }
}

/// The place across a pin says, from the cells its formula refers to: `formula` is the pin's formula, `None` for a number, `value` what the pin gives now, `shape` the `ID` of the
/// shape the item stands against and `wide` its width. Center and Right Edge refer to the same cell and are told by the value, within `near`. `None` where the pin is no form of the list.
pub(super) fn read_across(formula: Option<&str>, value: f64, shape: u32, wide: f64, near: f64) -> Option<Horizontal> {
    let refers = match formula {
        Some(text) => refers_of(text, shape, Axis::Across),
        None if value.abs() <= near => return Some(Horizontal::LeftEdge),
        None => return None,
    };
    let by_value = |first: Horizontal, second: Horizontal| {
        if (value - wide * 0.5).abs() <= near {
            Some(first)
        } else if (value - wide).abs() <= near {
            Some(second)
        } else {
            None
        }
    };
    Horizontal::ALL.into_iter().filter(|h| across_refers(*h) == refers).find_map(|h| match h {
        Horizontal::Center => by_value(Horizontal::Center, Horizontal::RightEdge),
        Horizontal::RightEdge => None,
        Horizontal::LeftEdge => (value.abs() <= near).then_some(h),
        other => Some(other),
    })
}

/// The place up a pin says, as [`read_across`] says the one across (Middle and Top Edge are told by the value).
pub(super) fn read_up(formula: Option<&str>, value: f64, shape: u32, high: f64, near: f64) -> Option<Vertical> {
    let refers = match formula {
        Some(text) => refers_of(text, shape, Axis::Up),
        None if value.abs() <= near => return Some(Vertical::BottomEdge),
        None => return None,
    };
    let by_value = |first: Vertical, second: Vertical| {
        if (value - high * 0.5).abs() <= near {
            Some(first)
        } else if (value - high).abs() <= near {
            Some(second)
        } else {
            None
        }
    };
    Vertical::ALL.into_iter().filter(|v| up_refers(*v) == refers).find_map(|v| match v {
        Vertical::Middle => by_value(Vertical::Middle, Vertical::TopEdge),
        Vertical::TopEdge => None,
        Vertical::BottomEdge => (value.abs() <= near).then_some(v),
        other => Some(other),
    })
}

/// census read Left with Above Shape (census step 2a); Below Shape, Top Edge and Bottom Edge are DiaCraft's by the far and edge places across.
pub(super) fn callout_width(shape: &str, now: f64, at: Position, least: f64) -> Written {
/// The pin up `y` of an item moved `lift` drawing units up (down where below 0). The move stands before the end every pin up of ours has, which tells it from one a person set.
pub(super) fn raised((formula, value): Written, lift: f64) -> Written {
pub(super) fn border(host: u32, shape: (f64, f64), position: Position, stack: &[Boxed], pad: f64, outside: &Gap) -> Option<[Written; 4]> {
#[cfg(kani)]
mod kani_proofs {
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        assert!(
            !ours_across(Some("Sheet.4!Width*1.5"), 3.0, 4, Horizontal::FarRight, 0.0),
            "a person's formula over the shape alone is not Far Right's"
        );
    }

}
