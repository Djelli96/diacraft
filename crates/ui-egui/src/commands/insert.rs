            "window.insertPicture" => self.command_enabled("insert.picture"),
            "window.callout" => self.callout_enabled(),
            "window.calloutFields" => self.command_enabled("callout.fields"),
            "window.hyperlinks" => self.links_enabled(),
            "window.screenTip" => self.screen_tip_enabled(),
            "window.editText" => self.edit_text_verdict(None).map(|_| ()),
            "window.followLink" => self.command_enabled("hyperlink.follow"),
            "window.field" => self.field_enabled(),
            "window.symbols" | "window.symbol" => self.symbol_enabled(),
            "window.insertPicture" => {
                let path = match p.get("path") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(path)) => Some(path.as_str()),
                    Some(_) => return Err(bad(id, "`path` must be text")),
                };
                self.command_insert_picture(path)?;
            }
            "window.callout" => {
                let style = match p.get("style") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(style)) => Some(style.as_str()),
                    Some(_) => return Err(bad(id, "`style` must be text")),
                };
                self.insert_callout(style)?;
            }
            "window.calloutFields" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_callout_fields();
                } else {
                    self.callout_fields_command(p)?;
                }
            }
            "window.hyperlinks" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_links();
                } else {
                    self.open_links()?;
                }
            }
            "window.screenTip" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_screen_tip();
                } else {
                    self.open_screen_tip()?;
                }
            }
            "window.followLink" => {
                let shape = number(id, p, "id")?
                    .filter(|n| *n >= 0.0 && n.fract() == 0.0 && *n <= f64::from(u32::MAX))
                    .ok_or_else(|| bad(id, "`id` must be a whole number, the shape"))?;
            }
            "window.field" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_field();
                } else {
                    self.open_field()?;
                }
            }
            "window.symbols" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_symbols();
                } else {
                    self.open_symbols()?;
                }
            }
            "window.symbol" => {
                self.command_symbol(text(id, p, "text")?)?;
            }
