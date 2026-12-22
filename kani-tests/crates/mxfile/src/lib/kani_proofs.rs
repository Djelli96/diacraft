//! Bounded admission of property text and formula nodes in the model builder.
//! The private model module exercises the same preflight and retained tallies as the importer.
//!
//! `model/arrows/kani_proofs.rs` holds the proofs of `nearest_end_size`, the size class of a line end.
use crate::model::charge_proofs;
use crate::{DrawioError, ErrorKind};

fn memory_refusal(_: u64) -> DrawioError {
    DrawioError::new(ErrorKind::TooBig, crate::error::class::OUT_OF_MEMORY, String::new())
}

#[kani::proof]
#[kani::stub(DrawioError::too_much_memory, memory_refusal)]
#[kani::unwind(8)]
fn importer_two_properties_pay_their_raw_payload() {
    charge_proofs::two_properties(kani::any(), kani::any());
}

#[kani::proof]
#[kani::stub(DrawioError::too_much_memory, memory_refusal)]
#[kani::unwind(8)]
fn importer_formula_reservation_only_admits_affordable_whole_nodes() {
    charge_proofs::formula(kani::any(), kani::any(), kani::any(), kani::any());
}
