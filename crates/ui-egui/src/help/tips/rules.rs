
/// What the settings say of the tips, as every tip reads them.
#[derive(Clone, Copy, Debug)]
}

impl Default for Rules {
    fn default() -> Rules {
        Rules { style: ScreenTipStyle::Descriptions, other: true, shapes: true, modal: false }
    }
}

