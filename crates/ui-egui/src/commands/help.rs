            // The buttons of the Spelling window act on the word it shows.
            "window.spellingAct" => {
                if self.spelling_dialog_open() { Ok(()) } else { Err("the Spelling window is not open".to_owned()) }
            }
            // Help works with no drawing open and with nothing selected.
            "window.help" | "window.contextHelp" | "window.masterHelp" => Ok(()),
            "window.search" => self.search_verdict(),
            "window.language" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_language_dialog();
                } else {
                    self.open_language_dialog().map_err(|words| bad(id, words))?;
                }
            }
            "window.spelling" => self.spelling_command()?,
            "window.spellingAct" => self.spelling_act_command(p)?,
            "window.customDictionaries" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_custom_dictionaries();
                } else {
                    self.custom_dictionaries_command().map_err(|msg| EngineError::Failed { cmd: id.to_owned(), msg })?;
                }
            }
