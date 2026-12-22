//! Kani proofs of this crate: the harnesses are in the `kani_k*` and `kani_proofs` child modules beside the functions they prove (see the
//! module notes there).
//!
//! - `records::kani_k10`: the writer's budget, the five charges of `Out` (and the EMF+ half of a Dual file).
//! - `target::kani_k10`: the numbers of the points records: a polypolygon's field size, the 16-bit test, a record's box and its growth.
//! - `path::kani_k10`: twice the area of a figure and the straight-line test of a line's outline.
//! - `target::kani_k13`: the viewport extent of a run's units of text, saturating, and exact within the writer's bounds.
//! - `num::kani_proofs`: rounding, a colour over another, padding, the frame's edge, the slots, the units of a run of text and a text
//!   cell's whole-pixel edges.
//! - `text::kani_proofs`: a text piece's length, the sum of its advances.
