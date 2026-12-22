}

impl Preview {
    /// The paper `draft` on the screen, on the page as this frame draws it in `area`: the window can change its size during the drag.
        let (x, y) = draft.origin;
        let (w, h) = draft.size;
        let top_left = view.to_screen(area, (x, y + h));
        let bottom_right = view.to_screen(area, (x + w, y));
        Self { rect: Rect::from_min_max(top_left, bottom_right), size: draft.size }
    }
}

