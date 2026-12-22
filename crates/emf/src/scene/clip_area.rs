
/// A clip in force: its path in twips, its rule and its box.
pub(crate) struct ClipArea {
}

impl ClipArea {
    pub(crate) fn new(path: BezPath, even_odd: bool) -> ClipArea {
        let bbox = path.bounding_box();
        ClipArea { path, even_odd, bbox }
    }
}

