//! The cells of an end glued to the whole of a shape, as the application writes them.
//!
//! **What an end glued to the whole of a shape holds** (`_WALKGLUE`-R1 and `_XFTRIGGER`-R1 to R2):
//! a `Connect` row with `ToPart` 3, **the formula `_WALKGLUE(<own trigger>,<other trigger>,WalkPreference)` in both of its end cells** (`BegTrigger` first for the begin's cells and
//! `EndTrigger` first for the end's), **and in its trigger cell (`BegTrigger` for the begin, `EndTrigger` for the end) the formula `_XFTRIGGER(Sheet.<target>!EventXFMod)`**, which
//! holds 2 while the end is glued.
//!
//! **Why DiaCraft writes it.** The application rebuilds glue from the formulas of the end cells when it loads a file, and drops, without a word, a `Connect` row whose end cell holds no
//! glue formula (observed in the application on a connector DiaCraft glued to a shape with no connection point, public issue 16: a copy whose end cells held the `_WALKGLUE` formulas and
//! whose trigger cell held an `_XFTRIGGER` that named the target stayed glued, and moved with it; with the end formulas and no trigger nothing stayed glued). Under the owner's standing
//! rule, that behaviour of the application replaces the "`_WALKGLUE` is never written" for the glue to the whole of a shape. Point glue is not changed: it is `PAR` and
//! `PNT` formulas, which a reader can work out.
//!
//! **What DiaCraft does with them** (unchanged): it cannot work out `_WALKGLUE`, so it keeps the formula as it is and writes the end's value by its own rule (`glue.rs` places an end whose cell calc cannot work out, whoever wrote it).
//! A connector made here and a connector read from a file are then the same to everything that
//! moves, copies, groups or deletes. The result of `_WALKGLUE` is a length with no unit (`_WALKGLUE`-R2), and the trigger's is a plain number.
use super::connectors::Which;
    for row in page.connects.iter().filter(|c| c.to_part == Some(super::glue::WHOLE_SHAPE)) {
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        sheet
            .cells
            .insert(CellName::new("BeginX"), Cell::with_formula("_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)", Some(Value::from_text("1"))));
        sheet
            .cells
            .insert(CellName::new("BeginY"), Cell::with_formula("_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)", Some(Value::from_text("2"))));
}
