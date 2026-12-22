/// The five generated files, as text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    pub weekdays: String,
}

impl Files {
    /// The files with their names, in the order they are written and reported.
    pub fn named(&self) -> [(&'static str, &str); 5] {
        [
            ("lcid.rs", &self.lcid),
            ("names.rs", &self.names),
            ("quotes.rs", &self.quotes),
            ("scripts.rs", &self.scripts),
            ("weekdays.rs", &self.weekdays),
        ]
    }
