        if dialog.draft.font.is_none()
            && let Mix::One(font) = self.font_mix()
        {
            dialog.start.font = font;
        }
