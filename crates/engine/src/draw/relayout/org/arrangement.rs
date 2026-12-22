/// How one manager's reports are set out (the choices of Arrange Subordinates).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// The page's choice (`ShapePlaceStyle` 0).
    Inherit,
    /// Side by side under the manager.
    Horizontal,
    /// In a column, a space to the right of the manager's middle line (for a flow across the page: below it).
    VerticalRight,
    /// In a column to the left (for a flow across the page: above).
    VerticalLeft,
}

        match self {
            Arrangement::Inherit => "inherit",
            Arrangement::Horizontal => "horizontal",
            Arrangement::VerticalRight => "vertical_right",
            Arrangement::VerticalLeft => "vertical_left",
        }
    }

        ARRANGEMENTS.into_iter().find(|a| a.name() == word)
    }

    /// The `ShapePlaceStyle` code that holds it, in a chart that flows `flow`.
        match self {
            Arrangement::Inherit => 0,
            Arrangement::Horizontal => place_code(Style::Hierarchy(flow, Align::Center)),
            Arrangement::VerticalRight => place_code(Style::CompactTree { run: Side::Down, level: Side::Right }),
            Arrangement::VerticalLeft => place_code(Style::CompactTree { run: Side::Down, level: Side::Left }),
        }
    }

    /// What a `ShapePlaceStyle` code says (0 and 15: the page's; 1 to 6 and 16 to 27: across; 7 to 14: hanging, to the right for levels that go right or down, else to the left).
                Style::CompactTree { level: Side::Left | Side::Up, .. } => Arrangement::VerticalLeft,
                _ => Arrangement::VerticalRight,
            },
            1..=6 | 16..=27 => Arrangement::Horizontal,
            _ => Arrangement::Inherit,
        }
    }
}

