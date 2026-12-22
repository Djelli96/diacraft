    pub(super) style: &'a Style,
    pub(super) paints: Paints,
    pub(super) place: Place,
}

impl Cx<'_> {
    /// The cell's size in px as its frame has it: its box, with the sides swapped for a frame turned a quarter.
        let (w, h) = (self.place.rect.width, self.place.rect.height);
        self.turned.map_or((w, h), |turned| turned.size((w, h)))
    }

    /// The flips the frame holds: the file's `flipH` and `flipV`, changed about for a frame turned a quarter; none for a group, whose outline is mirrored.
        if self.group {
            return (false, false);
        }
        let file = (self.style.flag(Key::FlipH), self.style.flag(Key::FlipV));
        self.turned.map_or(file, |turned| turned.flips(file))
    }

    /// The direction that turns the shape's outline inside its box: none for a shape whose frame is turned, which is built in the turned frame.
        if self.turned.is_some() { Direction::East } else { self.style.direction() }
    }
}

