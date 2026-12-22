#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Add {
    /// Shape Data: a row of the Shape Data section.
    Data,
    /// Link: a row of the Hyperlinks section.
    Link,
    /// Shape Action: a row of the selected Actions section.
    Action,
}

impl Add {
    /// The section as the engine's `sheet.add_row` and `sheet.add_section` name it.
    pub fn section(self) -> &'static str {
        match self {
            Add::Data => "Prop",
            Add::Link => "Hyperlink",
            Add::Action => "Actions",
        }
    }

    /// What the window titles the section.
    pub fn label(self) -> &'static str {
        match self {
            Add::Data => "Shape Data",
            Add::Link => "Hyperlinks",
            Add::Action => "Actions",
        }
    }

    /// The section a text names: its name or its label, in any letter case.
    pub fn from_word(text: &str) -> Option<Add> {
        [Add::Data, Add::Link, Add::Action]
            .into_iter()
            .find(|a| a.section().eq_ignore_ascii_case(text.trim()) || a.label().eq_ignore_ascii_case(text.trim()))
    }

    /// The section a control's args name (`{"section": "Prop"}`).
        let v: Value = serde_json::from_str(args).ok()?;
        Add::from_word(v.get("section")?.as_str()?)
    }
}

