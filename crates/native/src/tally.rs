//! The read's counting hooks as shipped: nothing is counted.

/// Takes the number of blobs a read inflated on threads before its decode asked for them.
pub(crate) fn inflated_ahead(_count: usize) {}
