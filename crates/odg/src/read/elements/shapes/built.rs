/// A shape read: the shape, its `draw:z-index`, and the box it takes up on the page.
pub(crate) struct Built {
    pub shape: Shape,
    pub z: Option<i64>,
    pub bounds: Bounds,
    /// The shape's own style carried tier 2, which was put over what the markup gave.
    pub tier2: bool,
    /// The keys of the tier-2 items that were stale (their native outputs changed) and were left out (tier 3).
    pub stale: Vec<crate::ext::fingerprint::Key>,
    /// The `Master` and `MasterShape` of the link that was left out as stale.
    pub stale_link: Option<crate::index::MasterLink>,
    /// The native outputs of the shape's markup that its tier-2 items rest on, as the file has them: what the writer stamps a missing fingerprint from.
    pub natives: Option<crate::ext::tier3::Natives>,
    /// The formulas of a member group's frame and pose from its entry: put over the cells the reader rebuilds once the group round it has measured the member in its own frame.
}

impl Built {
    /// The points the shape takes up on the page.
        self.corners.as_deref().copied().unwrap_or_else(|| turned::box_corners(self.bounds))
    }

        if !self.stale.is_empty() {
            index.note_stale(self.shape.id, std::mem::take(&mut self.stale), self.stale_link.take());
        }
    }
}

