//! Whether the rows of a text ride in DiaCraft's data.

use diacraft_doc::{Shape, Sheet};

use crate::write::paragraphs::runs::{rides_anew, row_holds_unsaid, shows_no_character};

/// **Whether the text's rows of `sheet` ride whole in DiaCraft's data**: one of its `Character` or `Paragraph` sections holds a formula, which no run's or paragraph's style can
/// say, or a cell whose value its style does not give back ([`row_holds_unsaid`]). The retext then writes the values ([`crate::write::paragraphs::runs::Rows::of_values`]), and a row that no
/// character uses is no loss.
pub(crate) fn text_rows_ride(sheet: &Sheet, steps: &mut u64) -> bool {
    let rides = |section: &diacraft_doc::Section, paragraph: bool, steps: &mut u64| {
        holds_a_formula(section, steps) || section.rows.iter().any(|row| row_holds_unsaid(row, paragraph))
    };
    sheet.sections.iter().any(|section| match section.name.as_str() {
        "Character" => rides(section, false, steps),
        "Paragraph" => rides(section, true, steps),
        _ => false,
    })
}

/// Whether the rows of the text of `new` ride in DiaCraft's data in a save over the text of `old`: they do whole ([`text_rows_ride`]), the text holds what no markup says and the file's does not ([`rides_anew`]), or
/// **it shows no character, and no markup says the look of the words typed there later** (a style sheet or a theme gives it).
pub(crate) fn rows_ride_over(old: &Shape, new: &Shape, palette: &dyn Fn(i64) -> Option<String>, steps: &mut u64) -> bool {
    text_rows_ride(&new.sheet, steps) || shows_no_character(new.text.as_ref()) || rides_anew(old, new, palette, steps)
}

/// Whether a cell of `section`, its own or a row's, holds a formula of its own or one it inherits. A step for each row.
fn holds_a_formula(section: &diacraft_doc::Section, steps: &mut u64) -> bool {
    let formula = |c: &diacraft_doc::Cell| matches!(c.formula, diacraft_doc::FormulaSlot::Local(_) | diacraft_doc::FormulaSlot::Inherit);
    *steps = steps.saturating_add(section.rows.len() as u64);
    section.cells.values().any(formula) || section.rows.iter().any(|r| r.cells.values().any(formula))
}
