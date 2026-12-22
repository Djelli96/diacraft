impl PreviewWork {
    /// The drawing that shows what was asked, or why there is none: words for the person, **empty for a command that a press would refuse too**. The work that costs: run it off the
    /// window's thread.
    pub fn run(self) -> std::result::Result<Document, String> {
        match self.0 {
            Work::Theme(work) => work.run().map(|made| made.document).map_err(|problem| problem.to_string()),
            Work::Command(work) => match work.run() {
                Ok(CommandPreview::Shown(document)) => Ok(*document),
                Ok(CommandPreview::TooLarge(words)) => Err(words),
                Err(_) => Err(String::new()),
            },
        }
    }
}

