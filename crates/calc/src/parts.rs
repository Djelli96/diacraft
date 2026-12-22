//! The names a formula finds a master or a style by (the last of gap F40).
//! inherited, a step for each [`SEARCHED_PER_STEP`] bytes searched and a step a node of a formula that may matter, and [`crate::commit_changed_across`] works them out in the one commit
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::mem::{size_of, size_of_val};
use std::ops::{ControlFlow, Range};
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Lookup, Owner, Sheet, SheetRef, Source};
use crate::affected::Reader;
use crate::changes::{SectionFormulas, each_formula};
use crate::eval::{Env, Evaluator};
use crate::fn_doc::{cut_suffix, master_of};
use crate::pages::Gathered;
use crate::recalc::walk_sheets_until;
use crate::rules::KEY_BYTES;

    masters: BTreeSet<Arc<str>>,
    /// The names that find another style, or none, or find one where none was found.
    styles: BTreeSet<Arc<str>>,
    /// The `ID`s of the masters whose names changed, and of those added or taken away.
    renamed_masters: BTreeMap<u32, NameChange>,
    /// The same for the styles.
    renamed_styles: BTreeMap<u32, NameChange>,
}
struct NameChange {
    part: NameForms,
    instance: NameForms,
    membership: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NameForms {
    local: bool,
    universal: bool,
}

impl NameChange {
    fn between(was: Option<&Names>, now: Option<&Names>) -> Self {
struct Uses {
    /// A qualifier names a part whose lookup changed, or a dynamic evaluation may read such a name.
    named: bool,
    /// It calls `MASTERNAME` or `NAME` of the sheet it is worked out on.
    own_name: bool,
    /// Its static qualified calls in the walk's list, shared by every sheet that inherits the formula.
    qualified: Range<usize>,
    /// A sheet-returning call chooses a target at run time.
    dynamic_name: bool,
    /// It calls `USE` with a name of a master that finds another now.
    uses_master: bool,
    /// It calls `THEME`, which reads the master a `USE` of its sheet names.
    theme: bool,
}

impl Uses {
    fn any(&self) -> bool {
struct QualifiedName {
    path: Vec<Qualifier>,
    master_name: bool,
    /// None for a language computed at run time, which may read either form.
    universal: Option<bool>,
}

impl QualifiedName {
    fn changed(&self, ev: &mut Evaluator<'_, '_>, names: &PartNames, env: &Env) -> bool {
/// What one walk of the drawing keeps from one sheet to the next.
struct Walk<'n> {
    names: &'n PartNames,
    words: Vec<&'static [u8]>,
    /// What each formula searched reads, by the allocation it is held in (the document holds it for the walk).
    searched: HashMap<usize, Uses>,
    qualified: Vec<QualifiedName>,
    /// The bytes searched and the places looked at that are not yet charged.
    unpaid: usize,
    sheets_left: usize,
    sections: SectionFormulas,
    /// The formulas of each master shape looked at that read something of the names.
    masters: HashMap<SheetRef, Arc<Vec<(CellAddr, Uses)>>>,
    /// Whether a style holds a formula that reads something of the names: only then are the cells a sheet holds as `Inh` asked for the formula a style gives them.
    styled: bool,
}

impl Walk<'_> {
    fn visit_sheet(&mut self, ev: &mut Evaluator<'_, '_>) -> bool {
    /// Resolve the static calls on the sheet evaluating the cell, including a master's rebinding of Sheet.<id>.
    fn qualified_changed(&self, ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, addr: &CellAddr, range: Range<usize>) -> bool {
    fn formulas_of(&mut self, ev: &mut Evaluator<'_, '_>, sheet: &SheetRef, data: &Sheet) -> Vec<(CellAddr, Uses)> {
    fn own_formulas(&mut self, ev: &mut Evaluator<'_, '_>, data: &Sheet) -> Vec<(CellAddr, Uses)> {
