//! Optional evidence for a position controlled by a formula on a group member. Values are the positions the emitted
//! native markup gave, in inches from the lower-left corner of the box the reader reconstructed for the immediate group.
use diacraft_doc::{Cell, Cells, FormulaSlot, Value};

pub(crate) const ATTR: &str = "member-positions";
pub(crate) const AXES: [&str; 6] = ["PinX", "PinY", "BeginX", "BeginY", "EndX", "EndY"];

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct Positions(pub [Option<f64>; 6]);

impl Positions {
    pub fn native(centre: (f64, f64), ends: Option<[(f64, f64); 2]>, carried: &Cells) -> Self {
        let mut values = [Some(centre.0), Some(centre.1), None, None, None, None];
        if let Some([(bx, by), (ex, ey)]) = ends {
            values = [Some(centre.0), Some(centre.1), Some(bx), Some(by), Some(ex), Some(ey)];
        }
        for (value, axis) in values.iter_mut().zip(AXES) {
            *value = value.filter(|n| n.is_finite() && controlled(carried, axis));
        }
        Self(values)
    }

    pub fn any(&self) -> bool {
        self.0.iter().any(Option::is_some)
    }

    pub fn in_group(self, x: f64, y: f64) -> Self {
        let mut out = self;
        for (at, v) in out.0.iter_mut().enumerate() {
            *v = v.map(|n| n - if at % 2 == 0 { x } else { y }).filter(|n| n.is_finite());
        }
        out
    }

    pub fn text(&self) -> String {
        let mut out = String::from("1");
        for v in self.0 {
            out.push(' ');
            match v {
                Some(n) => out.push_str(&format!("{n:e}")),
                None => out.push('-'),
            }
        }
        out
    }

    pub fn parse(text: &str) -> Option<Self> {
        // Six finite doubles (including their exponents), six separators and the version.
        if text.len() > 256 {
            return None;
        }
        let mut fields = text.split_ascii_whitespace();
        if fields.next()? != "1" {
            return None;
        }
        let mut out = Self::default();
        for v in &mut out.0 {
            let field = fields.next()?;
            if field != "-" {
                *v = Some(field.parse::<f64>().ok().filter(|n| n.is_finite())?);
            }
        }
        fields.next().is_none().then_some(out)
    }
}

pub(crate) fn controlled(cells: &Cells, axis: &str) -> bool {
    cells.get(axis).is_some_and(|c| matches!(c.formula, FormulaSlot::Inherit | FormulaSlot::Local(_)))
}

pub(crate) fn any_formula(cells: &Cells) -> bool {
    AXES.into_iter().any(|axis| controlled(cells, axis))
}

/// Whether `read`, a place that a read measured from the corner of a group, stands for the place `written`: a number under the same formula, **whatever the number is**. The corner is that of the
/// boxes in the markup, whose lengths are on a grid, and the box of a path with two ends is larger than its frame. The caller's check of the file made names each place that is another.
pub(crate) fn measured_alike(written: &Cell, read: &Cell) -> bool {
    let place = |cell: &Cell| cell.value.as_ref().and_then(Value::number).is_some_and(f64::is_finite);
    place(written) && place(read) && written.formula.text() == read.formula.text() && written.error == read.error
}

/// Whether a measured coordinate moved farther than ODF's normal length rounding.
pub(crate) fn moved(written: f64, now: f64) -> bool {
    written.is_finite() && now.is_finite() && (now - written).abs() > super::tier3::FRAME_TOLERANCE
}
