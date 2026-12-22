//! time a lookup needs it, with an explicit stack (a part is nested at most [`MAX_SHAPE_DEPTH`] deep, and nothing here recurses).
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{MAX_SHAPE_DEPTH, Master, ShapeList};
#[derive(Clone, Copy)]
struct Entry {
    parent: u32,
    at: u32,
}

    names: PeerNames,
    nameless: HashMap<Arc<str>, HashMap<u32, u32>>,
}
