
/// Where the dialog looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Selection,
    Page,
    All,
}

impl Scope {

    /// The word the engine and `window.find` take.
    pub const fn name(self) -> &'static str {
        match self {
            Scope::Selection => "selection",
            Scope::Page => "page",
            Scope::All => "all",
        }
    }

    pub fn from_name(name: &str) -> Option<Scope> {
        Scope::ALL.into_iter().find(|s| s.name().eq_ignore_ascii_case(name))
    }

        match self {
            Scope::Selection => "Selection",
            Scope::Page => "Current page",
            Scope::All => "All pages",
        }
    }
}
