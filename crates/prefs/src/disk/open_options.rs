/// How to open a profile on the desktop.
pub struct OpenOptions {
    pub location: Location,
    /// What the folder rules look at: the environment, the program's folder, the platform's folder. A test gives its own.
    pub probe: Probe,
    /// Where the first editing language comes from.
    pub locale: LocaleSource,
    /// The quiet period after a change before it is saved.
    pub debounce: Duration,
}

impl OpenOptions {
    /// The options for `location`: the real environment, the system's language, a half-second quiet period.
    pub fn new(location: Location) -> OpenOptions {
        OpenOptions { location, probe: Probe::default(), locale: LocaleSource::System, debounce: DEFAULT_DEBOUNCE }
    }

    /// What the folder rules look at.
    pub fn probe(mut self, probe: Probe) -> OpenOptions {
        self.probe = probe;
        self
    }

    /// Where the first editing language comes from.
    pub fn locale(mut self, locale: LocaleSource) -> OpenOptions {
        self.locale = locale;
        self
    }

    /// The quiet period after a change before it is saved.
    pub fn debounce(mut self, debounce: Duration) -> OpenOptions {
        self.debounce = debounce;
        self
    }
}

