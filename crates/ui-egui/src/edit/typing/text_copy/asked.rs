/// What Home > Copy or Cut asked of the box that is open, until the box is drawn.
#[derive(Clone, Copy)]
    Copy,
    Cut,
}

impl Asked {
    /// Hands the box `field`, before it is drawn, the event its key would send: with the keyboard, which the press on the ribbon may have taken, and with the
    /// characters `selected` in it. egui gathers the selection of a field that lost the keyboard into a caret, so it is set again where it was. → the event, for
        ctx.memory_mut(|m| m.request_focus(field));
        if let Some(selected) = selected {
        }
        let event = match self {
            Self::Copy => Event::Copy,
            Self::Cut => Event::Cut,
        };
        ctx.input_mut(|i| i.events.push(event.clone()));
        event
    }
}

