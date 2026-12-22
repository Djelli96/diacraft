/// The frame a connector's cells are measured in: its group's, or the page's.
#[derive(Clone, Copy)]
}

impl Space {
    /// A place of the page (px) in the frame, in inches.
        match &self.group {
            Some(g) => groups::frame_point(g, p),
            None => groups::page_point(self.origin, self.height, p),
        }
    }
}
