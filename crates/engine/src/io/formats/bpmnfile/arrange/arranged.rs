/// What the arranging did beside placing the drawing.
#[derive(Debug, Default)]
        self.left_unrouted = self.left_unrouted.saturating_add(page.left_unrouted);
        self.refused = self.refused.take().or(page.refused);
    }
}

