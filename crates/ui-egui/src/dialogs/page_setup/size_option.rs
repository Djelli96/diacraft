/// The Page Size tab's choices, in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// Let DiaCraft expand the page as needed: Auto Size.
    Auto,
    /// Pre-defined size: a family and a size of it.
    Predefined,
    /// Custom size: a width and a height typed.
    Custom,
    /// Same as printer paper size.
    Paper,
    /// Size to fit drawing contents: `page.fit_to_drawing` on OK.
    Fit,
}

impl SizeOption {
    /// The word the window reports (`pageSetupSize`'s `choice`).
        match self {
            SizeOption::Auto => "auto",
            SizeOption::Predefined => "predefined",
            SizeOption::Custom => "custom",
            SizeOption::Paper => "paper",
            SizeOption::Fit => "fit",
        }
    }
}
