
/// What one frame's input says to a resize: where the pointer is, the keys held and the buttons.
        ctx.input(|i| Self {
            pointer: i.pointer.latest_pos().filter(|p| p.x.is_finite() && p.y.is_finite()),
            mods: held_keys(i),
            pressed: i.pointer.button_pressed(PointerButton::Primary),
            released: i.pointer.primary_released(),
            down: i.pointer.primary_down(),
            escape: i.key_pressed(Key::Escape),
            lost_focus: i.events.iter().any(|event| matches!(event, egui::Event::WindowFocused(false))),
        })
    }
}

