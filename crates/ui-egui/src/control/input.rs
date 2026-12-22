pub const MAX_SYNTHETIC_EVENTS: usize = 1024;
        Some(v) => v.as_u64().filter(|n| *n <= most).map(|n| n.max(1)).ok_or_else(|| format!("`{key}` must be a whole number from 0 to {most}")),
    }
}

fn modifiers(params: &Map<String, Value>) -> Modifiers {
    let on = |k: &str| params.get(k).and_then(Value::as_bool).unwrap_or(false);
    let (ctrl, shift, alt) = (on("ctrl"), on("shift"), on("alt"));
    Modifiers { alt, ctrl, shift, mac_cmd: false, command: ctrl }
            (Some(x), Some(y)) => Ok(pos2(x as f32, y as f32)),
        let mods = modifiers(params);
        match method {
            "ui.move" => {
            }
            "ui.click" => {
                let button = button(params);
            }
            "ui.drag" => {
                let to = pos2(tx as f32, ty as f32);
                let steps = whole(params, "steps", 8, MAX_DRAG_STEPS)?;
                let button = button(params);
            }
            "ui.release" => {
                let given = params.get("element").is_some_and(|v| !v.is_null()) || params.get("x").is_some_and(|v| !v.is_null());
                let at = if given { Some(self.target(params, "element", "x", "y")?) } else { None };
                let button = button(params);
            }
            "ui.wheel" => {
                let unit = if params.get("unit").and_then(Value::as_str) == Some("point") { MouseWheelUnit::Point } else { MouseWheelUnit::Line };
            }
            "ui.key" => {
            }
            _ => {
                self.reserve(1)?;
                self.synthetic.push(Event::Text(text.chars().take(1000).collect()));
            }
        }
        ctx.request_repaint();
        Ok(Value::Null)
fn button(params: &Map<String, Value>) -> PointerButton {
    match params.get("button").and_then(Value::as_str) {
        Some("right" | "secondary") => PointerButton::Secondary,
        Some("middle") => PointerButton::Middle,
        _ => PointerButton::Primary,
    }
}
