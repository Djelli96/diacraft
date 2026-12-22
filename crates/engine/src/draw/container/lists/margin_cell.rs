    /// A cross-functional frame's `User.visMargins`: the length the Margins menu marks.
    Frame,
    /// A lane's `User.msvSDContainerMargin`, which takes the frame's length.
    Lane,
}

impl MarginCell {
    /// The `User` row that holds it.
        match self {
            MarginCell::Frame => FRAME_MARGIN_ROW,
            MarginCell::Lane => LANE_MARGIN_ROW,
        }
    }
}

