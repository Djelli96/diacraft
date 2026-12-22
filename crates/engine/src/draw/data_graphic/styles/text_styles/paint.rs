/// What the settings of an item ask of its fill and line.
#[derive(Clone, Copy)]
        Paint {
            filled: settings::is(item, FILL.caption, "Filled"),
            outlined: settings::is(item, BORDER.caption, "Outline"),
            underlined: settings::is(item, BORDER.caption, "Bottom"),
        }
    }
}

