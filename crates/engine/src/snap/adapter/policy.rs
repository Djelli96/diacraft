    /// Which side of a box meets which line of another shape.
    pub matching: cs::Matching,
    /// Whether a box lines up with every shape of the page, and not only those within reach of it.
    pub align_anywhere: bool,
    pub spacing_row: cs::SpacingRow,
    pub spacing_gaps: cs::SpacingGaps,
    pub nudge_places: cs::TravelPlaces,
    /// A turned shape lines up by its own sides with the like sides of shapes turned the same way and with slanted guides parallel to them, and a turned or flipped shape's resize
    pub turned_sides: bool,
    /// A connection point of the moving shapes is pulled to a line guide as an edge or a middle is (`guide_point.rs`).
    pub points_to_guides: bool,
    /// The lines of the room of the container the subject would join are targets of the dynamic grid (`room.rs`).
    pub room_lines: bool,
}

impl Policy {
        matching: cs::Matching::SameSide,
        align_anywhere: true,
        spacing_row: cs::SpacingRow::Band,
        spacing_gaps: cs::SpacingGaps::Row,
        marks: cs::MarkRule::Coincident,
        line_span: cs::LineSpan::EachSide,
        path_boxes: true,
        locked_places: cs::TravelPlaces::OnLine,
        nudge_places: cs::TravelPlaces::OnLine,
        turned_sides: true,
        // A connection point of the shape lines up with a guide as its edges do, and the dynamic grid draws the room of a container.
        points_to_guides: true,
        room_lines: true,
    };
}

