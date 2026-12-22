/// A direction as a command says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
        Some(match word {
            "top_to_bottom" => Way::Flow(Flow::TopToBottom),
            "left_to_right" => Way::Flow(Flow::LeftToRight),
            "bottom_to_top" => Way::Flow(Flow::BottomToTop),
            "right_to_left" => Way::Flow(Flow::RightToLeft),
            "level_first" => Way::LevelFirst,
            "upright_first" => Way::UprightFirst,
            _ => return None,
        })
    }

    pub(super) const fn word(self) -> &'static str {
        match self {
            Way::Flow(flow) => flow.word(),
            Way::LevelFirst => "level_first",
            Way::UprightFirst => "upright_first",
        }
    }
}

