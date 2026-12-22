/// How the `direction` of an annotation that opens as its master turns its frame: a number of quarter turns clockwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// 1 for `south`, 2 for `west`, 3 for `north`.
    quarters: u8,
}

impl Turned {
    /// How the style of a vertex turns its frame: `Some` for a shape the key table draws by a row that `turns` whose `direction` is one of the three that turn, a vertex with no member and
    /// no picture (`group`); `None` for every other shape and for a `direction` that turns nothing (a word that is none of the four reads as `east`, S-R5).
        let quarters = match style.direction() {
            Direction::East => return None,
            Direction::South => 1,
            Direction::West => 2,
            Direction::North => 3,
        };
        // A name that has no such row is left at once: this runs for each end of a connector too.
        library::find(style.text(Key::Shape)?, icon_of(style).map(|(_, icon)| icon)).filter(|row| row.turns())?;
        library_row(style, group).filter(|row| row.kind == library::Kind::Master && row.turns())?;
        Some(Turned { quarters })
    }

    /// The frame's size for the cell's `(w, h)`: the sides change places for a quarter turn or three.
        if self.quarters % 2 == 1 { (h, w) } else { (w, h) }
    }

    /// The frame's flips `(FlipX, FlipY)` for the file's `(flipH, flipV)`: draw.io changes them about for a quarter turn or three, mirrors, and then turns.
        if self.quarters % 2 == 1 { (v, h) } else { (h, v) }
    }

    /// The turn in degrees, clockwise on the page.
        f64::from(self.quarters) * 90.0
    }

    /// The quarter turns clockwise.
        self.quarters
    }

    /// The word of the file's `direction` that this is, as `User.drawio_turned` keeps it.
