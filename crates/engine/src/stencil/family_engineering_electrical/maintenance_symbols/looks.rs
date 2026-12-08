//! The builder of each master, written by `work/emit.txt` from the builders `draw.rs` holds: a
//! classic master whose look the spec words as its current namesake's is drawn by that builder, and a master with none yet by the placeholder.

use super::super::kit::Cv;
use super::draw;

/// The builder of master `id`, `None` for a master the family does not draw yet.
pub(in crate::stencil) fn builder(id: &str) -> Option<fn(&mut Cv)> {
    Some(match id {
        "ee-maintenance-symbols.signal-generator" => draw::signal_generator,
        "ee-maintenance-symbols.reference-signal" => draw::reference_signal,
        "ee-maintenance-symbols.test-signal" => draw::test_signal,
        "ee-maintenance-symbols.transmitter-pulse" => draw::transmitter_pulse,
        "ee-maintenance-symbols.energize-relay-signal" => draw::energize_relay_signal,
        "ee-maintenance-symbols.signal-code" => draw::signal_code,
        "ee-maintenance-symbols.feedback" => draw::feedback,
        "ee-maintenance-symbols.linear-element" => draw::linear_element,
        "ee-maintenance-symbols.composite-circuit" => draw::composite_circuit,
        "ee-maintenance-symbols.amplifier" => draw::amplifier,
        "ee-maintenance-symbols.switch" => draw::switch,
        "ee-maintenance-symbols.relay-contacts" => draw::relay_contacts,
        "ee-maintenance-symbols.relay-coil" => draw::relay_coil,
        _ => return None,
    })
}
