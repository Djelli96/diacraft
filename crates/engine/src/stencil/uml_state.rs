//! UML State Machine (`uml-state`, GUID series 13): the eight masters of the reference stencil: the states, the pseudostates and the note, filled by. The descriptors, facts and figures are the family's
//! (`family_software_notation`); this module holds the stencil's listing in the order the Shapes window shows it.

use super::MasterSpec;
use super::family_software_notation::masters;

pub(super) static MASTERS: [MasterSpec; 8] = [
    masters::UML_STATE_STATE,
    masters::UML_STATE_STATE_WITH_INTERNAL_BEHAVIOR,
    masters::UML_STATE_COMPOSITE_STATE,
    masters::UML_STATE_SUBMACHINE_STATE,
    masters::UML_STATE_INITIAL_STATE,
    masters::UML_STATE_FINAL_STATE,
    masters::UML_STATE_CHOICE,
    masters::UML_STATE_NOTE,
];

/// The search words of the master with this id, space separated, or `""`: the family's words are read first (`family_software_notation::tables::words`).
pub(super) fn keywords(_master_id: &str) -> &'static str {
    ""
}
