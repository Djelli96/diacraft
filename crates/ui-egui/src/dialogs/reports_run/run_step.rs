pub(crate) struct RunStep {
    pub(crate) csv: bool,
    pub(crate) path: String,
    pub(crate) separator: &'static str,
    pub(crate) all_pages: bool,
    pub(crate) message: Option<String>,
    /// The path came from the system's Save dialog, which asked about replacing a file already.
}

impl RunStep {
    pub(crate) fn new(choices: &Choices, path: String) -> RunStep {
        RunStep {
            csv: choices.csv,
            path,
            separator: choices.separator,
            all_pages: choices.all_pages,
            message: None,
            browsed: false,
            replace: None,
            hosted: None,
            host_pick: false,
            pick: None,
        }
    }

    /// What the window state says of the step: `{format, path, separator, pages, message}`.
    pub(crate) fn state(&self) -> Value {
        json!({
            "format": if self.csv { "csv" } else { "table" },
            "path": self.path,
            "separator": self.separator,
            "pages": if self.all_pages { "all" } else { "this" },
            "message": self.message,
        })
    }

    /// The Save dialog's answer, when it comes.
    pub(crate) fn take_pick(&mut self, ctx: &Context) {
                match path.file_name().filter(|_| self.host_pick) {
                    // A host's own dialog named a file in the engine's memory: the box shows its name alone.
                    Some(name) => {
                        self.path = name.to_string_lossy().into_owned();
                        self.hosted = Some(path);
                    }
                    None => {
                        self.path = path.to_string_lossy().into_owned();
                        self.hosted = None;
                    }
                }
                self.browsed = true;
                self.replace = None;
                self.message = None;
            }
        }
    }

    /// The box was edited: what was chosen with Browse no longer stands.
        self.browsed = false;
        self.replace = None;
        self.hosted = None;
        self.message = None;
    }
}

