
use diacraft_doc::{Cell, FormulaSlot};

use crate::read::names::Ns;
    /// own, no value, or data of its own beside them (the cell is carried whole, as before). **An inherited cell (`F="Inh"`) is written with its value too**: DiaCraft's data
    /// [`crate::write::own::decide_line_end`] for an edit that changes a line-end cell.
    /// the marker of its own for each ([`super::markers::DIAMOND`]) and not number 4's, the cell carried all the same. Set with `line` by [`crate::write::own::decide_line_end`].
    pub fx: Option<super::fx::Fill>,
    /// [`crate::write::own::decide_line_end`]). No cap known is the round one, which the reader and the renderer give a line that says none.
        // The reader sets it with `FillForegndTrans` only where the fill is a hatch over its ground (the owner's ruling (a)), and no attribute is its own.
    let class = super::markers::class_of_cell(
    let weight_pt = super::markers::weight_pt(line("LineWeight"))?;
    // The custom end (254) is drawn as number 4's marker and the filled diamond as its own; the cell is carried by the extension, which the caller sees to.
    let drawn = if edit.diamonds.contains(&arrow_cell) { super::markers::DIAMOND } else { super::markers::drawn_as(number) };
    let plan = super::markers::plan(drawn, class, weight_pt)?;
        op(Ns::Draw, local_width, Val::Text(super::markers::points_text(plan.width))),
        op(Ns::Draw, local_centre, if super::marker_art::is_centred(drawn) { Val::Text("true".to_owned()) } else { Val::Remove }),
    ])
}

#[cfg(test)]
mod tests {
    use diacraft_doc::Value;

    use super::*;
    use crate::write::fx::{Fill, HatchKey};

    fn val(text: &str) -> CellVal {
    /// reader gives the opacity (the owner's ruling (a)).
    #[test]
        assert_eq!(
            one("LineCap", "2"),
            Ok(vec![("stroke-linecap", Val::Text("square".into())), ("stroke-linejoin", Val::Text("miter".into()))]),
            "V7"
        );
        let one = |cell: &'static str, v: &str| {
            ops_for(cell, Some(&val(v)), &edit).map(|ops| ops.into_iter().map(|o| (o.local, o.val)).collect::<Vec<_>>())
        };
        let ops =
            |cell: &'static str, e: &StyleEdit| ops_for(cell, e.changes.iter().find(|(n, _)| *n == cell).and_then(|(_, v)| v.as_ref()), e).unwrap();
}
