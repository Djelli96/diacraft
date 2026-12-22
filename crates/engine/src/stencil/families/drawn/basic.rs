//! The masters of Basic Shapes (`basic`, series 1): 58 geometric figures drawn by DiaCraft in code. The twelve of the first
//! batch keep their ids and identities; the two stars and the cross that were drawn for Decorative Shapes keep theirs here (`family_general.rs`, which registers the aliases, the
//! catalogue and the finisher). `masters.rs` holds the descriptors, `facts.rs` the observed facts and `draw.rs` the geometry.

pub(super) mod draw;
pub(super) mod facts;
mod masters;

pub(super) use masters::MASTERS;
