//! The spelling of a style sheet's text that the cells do not hold.

use diacraft_doc::{HeldStyleValue, OdfStyle, Passthrough, RawAttrs, Row, RowKey, SectionKey, Sheet, TextGroup, stamp_text_group};

use crate::error::OdgError;
use crate::read::styling::styles::Spelled;
use crate::read::{Reader, cost, size_is_positive};
use crate::scripts;
use crate::write::paragraphs::runs::owned;

/// **Holds the spelling of the groups `Style` and `Size` of a style sheet when the cells would write another**: the attributes the file spelled (`spelled`), as written, are a held value of the
/// group in the sheet's own slot, stamped by the group's cell as read (bit 4 of `Style`, the underline's, left out). The writer says the held spelling while the stamp holds, and what the cells
/// say when an edit changed the group. Charged before it is made.
pub(super) fn hold(r: &mut Reader, spelled: &[Spelled], sheet: &Sheet, odf: &mut OdfStyle) -> Result<(), OdgError> {
    let Some(row) = sheet.section(&SectionKey::new("Character", None)).and_then(|s| s.row(&RowKey::Ix(0))) else { return Ok(()) };
    for group in [TextGroup::Style, TextGroup::Size] {
        if !row.cells.contains_key(group.id()) {
            continue;
        }
        let of_group: Vec<&Spelled> = spelled.iter().filter(|s| owned(group.id()).contains(&(s.ns, s.local))).collect();
        let as_cells = if group == TextGroup::Size { one_size(&of_group) } else { as_the_cells(r, &of_group, sheet, group) };
        if !as_cells {
            hold_group(r, &of_group, (row, group), odf)?;
        }
    }
    Ok(())
}

/// Whether the cells of `sheet` write for `group` what the file spelled: the cell `Style` is one number whose bits say the weight, the slant, the small capitals and the two of right-to-left
/// words, and a writer that says them from the cell writes every attribute, where a file stated the weight alone, or none (a style that only underlines).
fn as_the_cells(r: &mut Reader, spelled: &[&Spelled], sheet: &Sheet, group: TextGroup) -> bool {
    r.style_step();
    let Some(written) = crate::write::group_of_cells(sheet, group) else { return true };
    written.len() == spelled.len()
        && spelled.iter().all(|s| written.iter().any(|(ns, local, value)| *ns == s.ns && *local == s.local && *value == s.value))
}

/// Whether the file spelled one size for the words of every script type, which is what the cell says of them. A size that ODF 1.4 refuses is not said back, and is held by no spelling.
fn one_size(spelled: &[&Spelled]) -> bool {
    let Some(first) = spelled.iter().find(|s| s.local == "font-size") else { return true };
    let all = scripts::each("font-size").count() == spelled.len() && spelled.iter().all(|s| s.value == first.value);
    all || spelled.iter().any(|s| !size_is_positive(&s.value))
}

/// Holds `spelled` as the value of the group.
fn hold_group(r: &mut Reader, spelled: &[&Spelled], (row, group): (&Row, TextGroup), odf: &mut OdfStyle) -> Result<(), OdgError> {
    let bytes = spelled.iter().map(|s| s.name.len().saturating_add(s.value.len())).fold(0usize, usize::saturating_add);
    r.take_items(cost::HELD.saturating_add(spelled.len().saturating_mul(2)))?;
    r.take_bytes(bytes)?;
    odf.text_held.push(HeldStyleValue {
        group,
        stamp: Some(stamp_text_group(row, group)),
        attrs: RawAttrs::from_pairs(spelled.iter().map(|s| (s.name.as_str(), s.value.as_str()))),
        kept: Passthrough::new(),
    });
    Ok(())
}
