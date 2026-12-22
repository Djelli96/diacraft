/// The system the window runs on, as far as the choice of a GPU goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    MacOs,
    Windows,
    /// Linux and any other.
    Other,
}

impl System {
    /// The system this program is built for.
    pub const fn this() -> System {
        if cfg!(target_os = "macos") {
            System::MacOs
        } else if cfg!(target_os = "windows") {
            System::Windows
        } else {
            System::Other
        }
    }

    pub const fn probes(self) -> bool {
        matches!(self, System::MacOs | System::Windows)
    }
}

