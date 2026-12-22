}

impl Choice<'_> {
    /// The params of the control's command for the look `id`.
    fn params(&self, id: &str) -> Value {
        if self.adds { json!({"style": id}) } else { json!({"op": "style", "value": id}) }
    }

    /// The page shows the look `id` while the pointer rests on its tile (`gallery_preview.rs`).
        if let Some(command) = self.ctl.command {
            app.offer_preview(ui.ctx(), resp, enabled, command, || self.params(id));
        }
    }

    /// Sends the control's command with the look `id`, and closes the menu.
        if let Some(command) = self.ctl.command {
            app.run_ribbon_params(ui.ctx(), command, &self.params(id));
        }
        chosen(app, ui);
    }
}

